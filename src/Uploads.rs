use crate::Files::{ExpiresAfter, FileData, FileObject, FilePurpose};
use crate::{
    BinaryStream, Client, EncodeSegment, Error, MultipartBody, RawResponse, RequestOptions,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::{
    fmt,
    io::{ErrorKind, Read},
    path::Path,
};

const PartFieldName: &str = "data";
const ChunkFilename: &str = "upload";
const FallbackMime: &str = "application/octet-stream";

/// Explicit in-memory upload metadata requires both the declared bytes and filename.
/// The native construction boundary cannot omit either:
///
/// ```compile_fail
/// use openai::{Files::FilePurpose, Uploads::UploadCreateRequest};
/// let _ = UploadCreateRequest {
///     bytes: 9, mimeType: "application/octet-stream".into(),
///     purpose: FilePurpose::Assistants, expiresAfter: None,
/// };
/// ```
/// ```compile_fail
/// use openai::{Files::FilePurpose, Uploads::UploadCreateRequest};
/// let _ = UploadCreateRequest {
///     filename: "example.bin".into(), mimeType: "application/octet-stream".into(),
///     purpose: FilePurpose::Assistants, expiresAfter: None,
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadCreateRequest {
    pub bytes: u64,
    pub filename: String,
    #[serde(rename = "mime_type")]
    pub mimeType: String,
    pub purpose: FilePurpose,
    #[serde(rename = "expires_after", skip_serializing_if = "Option::is_none")]
    pub expiresAfter: Option<ExpiresAfter>,
}

impl UploadCreateRequest {
    pub fn New(
        bytes: u64,
        filename: impl Into<String>,
        mimeType: impl Into<String>,
        purpose: FilePurpose,
    ) -> Self {
        Self {
            bytes,
            filename: filename.into(),
            mimeType: mimeType.into(),
            purpose,
            expiresAfter: None,
        }
    }

    fn Validate(&self) -> Result<(), Error> {
        if self.filename.trim().is_empty()
            || self.filename.contains(['/', '\\'])
            || self.filename.chars().any(char::is_control)
            || self.mimeType.trim().is_empty()
            || self.mimeType.chars().any(char::is_control)
        {
            return Err(Error::InvalidRequest(
                "Invalid upload filename or media type".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadCompleteRequest {
    #[serde(rename = "part_ids")]
    pub partIds: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Upload {
    pub id: String,
    pub bytes: u64,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub filename: String,
    pub object: String,
    pub purpose: String,
    pub status: String,
    #[serde(default)]
    pub file: Option<FileObject>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadPart {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: String,
    #[serde(rename = "upload_id")]
    pub uploadId: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkUploadOptions {
    pub partSize: usize,
    pub maxParts: usize,
    pub md5: Option<String>,
}

impl Default for ChunkUploadOptions {
    fn default() -> Self {
        Self {
            partSize: 64 * 1024 * 1024,
            maxParts: 10_000,
            md5: None,
        }
    }
}

/// Metadata for an explicitly selected path. Absent values derive from the
/// opened file; explicit size/filename are provider metadata, not read bounds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UploadPathMetadata {
    pub filename: Option<String>,
    pub declaredBytes: Option<u64>,
    pub mimeType: String,
    pub purpose: FilePurpose,
}
impl UploadPathMetadata {
    pub fn New(mimeType: impl Into<String>, purpose: FilePurpose) -> Self {
        Self {
            filename: None,
            declaredBytes: None,
            mimeType: mimeType.into(),
            purpose,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UploadStage {
    Validate,
    Create,
    Part { index: usize },
    Complete,
}

#[derive(Debug)]
pub struct UploadWorkflowError {
    pub stage: UploadStage,
    pub uploadId: Option<String>,
    pub completedPartIds: Vec<String>,
    pub error: Box<Error>,
}

impl UploadWorkflowError {
    fn New(
        stage: UploadStage,
        uploadId: Option<&str>,
        completedPartIds: &[String],
        error: Error,
    ) -> Self {
        Self {
            stage,
            uploadId: uploadId.map(str::to_owned),
            completedPartIds: completedPartIds.to_vec(),
            error: Box::new(error),
        }
    }
}

impl fmt::Display for UploadWorkflowError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "Upload failed at {:?} after {} completed parts: {}",
            self.stage,
            self.completedPartIds.len(),
            self.error
        )
    }
}

impl std::error::Error for UploadWorkflowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.error.as_ref())
    }
}

// Each blocking read owns the selected reader, and relinquishes it to the
// caller only after at most one bounded chunk. A dropped/failed join cannot
// later schedule an HTTP request, nor expose the filesystem error path.
async fn ReadUploadChunk<R: Read + Send + 'static>(
    mut reader: R,
    size: usize,
) -> Result<(R, Vec<u8>), Error> {
    tokio::task::spawn_blocking(move || {
        let mut bytes = vec![0; size];
        let mut filled = 0;
        let mut interrupted = 0;
        while filled < size {
            match reader.read(&mut bytes[filled..]) {
                Ok(0) => break,
                Ok(n) if n <= size - filled => {
                    filled += n;
                    interrupted = 0;
                }
                Err(error) if error.kind() == ErrorKind::Interrupted && interrupted < 64 => {
                    interrupted += 1
                }
                _ => {
                    return Err(Error::InvalidRequest(
                        "Could not read selected upload source".into(),
                    ));
                }
            }
        }
        bytes.truncate(filled);
        Ok((reader, bytes))
    })
    .await
    .map_err(|_| Error::InvalidRequest("Selected upload source read worker failed".into()))?
}

pub struct UploadPartsResource<'a> {
    client: &'a Client,
}

impl UploadPartsResource<'_> {
    fn PartForm(uploadId: &str, data: FileData) -> Result<(String, MultipartBody), Error> {
        if uploadId.is_empty() {
            return Err(Error::InvalidRequest(
                "Expected a non-empty value for `upload_id` but received ''".into(),
            ));
        }
        let path = format!("uploads/{}/parts", EncodeSegment(uploadId)?);
        let body = MultipartBody::New().WithFile(
            PartFieldName,
            &data.filename,
            data.mimeType.as_deref().or(Some(FallbackMime)),
            data.bytes,
        )?;
        Ok((path, body))
    }
    pub async fn CreateRaw(&self, uploadId: &str, data: FileData) -> Result<RawResponse, Error> {
        let (path, body) = Self::PartForm(uploadId, data)?;
        self.client
            .RequestMultipartRaw(Method::POST, &path, &[], &body)
            .await
    }
    pub async fn OpenCreate(
        &self,
        uploadId: &str,
        data: FileData,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        let (path, body) = Self::PartForm(uploadId, data)?;
        self.client
            .OpenMultipartRawWithOptions(Method::POST, &path, &[], &body, options)
            .await
    }
    pub async fn Create(&self, uploadId: &str, data: FileData) -> Result<UploadPart, Error> {
        let (path, body) = Self::PartForm(uploadId, data)?;
        self.client
            .RequestMultipart(Method::POST, &path, &[], &body)
            .await
    }
}

pub struct UploadsResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Uploads(&self) -> UploadsResource<'_> {
        UploadsResource { client: self }
    }
}

impl<'a> UploadsResource<'a> {
    pub fn Parts(&self) -> UploadPartsResource<'a> {
        UploadPartsResource {
            client: self.client,
        }
    }

    pub async fn Create(&self, request: &UploadCreateRequest) -> Result<Upload, Error> {
        request.Validate()?;
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, "uploads", &[], Some(&body))
            .await
    }

    pub async fn Cancel(&self, uploadId: &str) -> Result<Upload, Error> {
        let path = format!("uploads/{}/cancel", EncodeSegment(uploadId)?);
        self.client.Request(Method::POST, &path, &[], None).await
    }

    pub async fn Complete(
        &self,
        uploadId: &str,
        request: &UploadCompleteRequest,
    ) -> Result<Upload, Error> {
        let path = format!("uploads/{}/complete", EncodeSegment(uploadId)?);
        let mut seen = BTreeSet::new();
        if request
            .partIds
            .iter()
            .any(|id| id.is_empty() || !seen.insert(id.as_str()))
        {
            return Err(Error::InvalidRequest(
                "Upload part identifiers must be nonempty and unique".into(),
            ));
        }
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, &path, &[], Some(&body))
            .await
    }

    /// Sequential file upload with bounded reads from a caller-selected regular
    /// path. Unlike the strict in-memory convenience, explicit metadata matches
    /// the pinned helper even if the declared byte count differs from file size.
    pub async fn UploadPathChunked(
        &self,
        path: &Path,
        metadata: UploadPathMetadata,
        options: ChunkUploadOptions,
    ) -> Result<Upload, UploadWorkflowError> {
        let bad = |error| UploadWorkflowError::New(UploadStage::Validate, None, &[], error);
        let filename = metadata
            .filename
            .filter(|name| !name.is_empty())
            .or_else(|| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .map(str::to_owned)
            })
            .ok_or_else(|| {
                bad(Error::InvalidRequest(
                    "Selected upload path has no usable filename".into(),
                ))
            })?;
        let selected = path.to_owned();
        let (file, actualBytes) = tokio::task::spawn_blocking(move || {
            let failed =
                || Error::InvalidRequest("Unable to open selected regular upload file".into());
            let before = std::fs::symlink_metadata(&selected).map_err(|_| failed())?;
            if !before.is_file() || before.file_type().is_symlink() {
                return Err(failed());
            }
            let file = std::fs::File::open(&selected).map_err(|_| failed())?;
            let opened = file.metadata().map_err(|_| failed())?;
            if !opened.is_file() {
                return Err(failed());
            }
            Ok((file, opened.len()))
        })
        .await
        .map_err(|_| {
            bad(Error::InvalidRequest(
                "Selected upload file open worker failed".into(),
            ))
        })?
        .map_err(bad)?;
        let request = UploadCreateRequest::New(
            metadata.declaredBytes.unwrap_or(actualBytes),
            filename,
            metadata.mimeType,
            metadata.purpose,
        );
        self.UploadReaderChunked(&request, file, actualBytes, options)
            .await
    }

    /// Caller-supplied owned blocking reader, consumed by Tokio blocking
    /// workers, with an independently known source byte bound. No implicit
    /// remote cancellation or unbounded in-memory loading.
    pub async fn UploadReaderChunked<R: Read + Send + 'static>(
        &self,
        request: &UploadCreateRequest,
        mut reader: R,
        actualBytes: u64,
        options: ChunkUploadOptions,
    ) -> Result<Upload, UploadWorkflowError> {
        let bad = |error| UploadWorkflowError::New(UploadStage::Validate, None, &[], error);
        request.Validate().map_err(bad)?;
        if options.partSize == 0
            || options.partSize > 64 * 1024 * 1024
            || options.maxParts == 0
            || options.maxParts > 10_000
        {
            return Err(bad(Error::InvalidRequest(
                "Invalid chunk size or count".into(),
            )));
        }
        let partSize = u64::try_from(options.partSize)
            .map_err(|_| bad(Error::InvalidRequest("Invalid chunk size".into())))?;
        let partCount = usize::try_from(actualBytes.div_ceil(partSize))
            .map_err(|_| bad(Error::InvalidRequest("Invalid chunk count".into())))?;
        if partCount > options.maxParts {
            return Err(bad(Error::InvalidRequest("Invalid chunk count".into())));
        }
        let metadataBytes = PartFieldName.len() + ChunkFilename.len() + FallbackMime.len();
        let largest = usize::try_from(actualBytes.min(partSize))
            .map_err(|_| bad(Error::InvalidRequest("Invalid chunk length".into())))?;
        if largest != 0
            && largest
                .checked_add(metadataBytes)
                .is_none_or(|size| size > self.client.MaxUploadBytes())
        {
            return Err(bad(Error::InvalidRequest(
                "Chunk upload would exceed configured multipart payload limit".into(),
            )));
        }
        let upload = self
            .Create(request)
            .await
            .map_err(|error| UploadWorkflowError::New(UploadStage::Create, None, &[], error))?;
        let uploadId = upload.id;
        if EncodeSegment(&uploadId).is_err() || upload.status != "pending" {
            return Err(UploadWorkflowError::New(
                UploadStage::Create,
                Some(&uploadId),
                &[],
                Error::InvalidResponse(
                    "Upload create response has incompatible identity or status",
                ),
            ));
        }
        let mut partIds = Vec::with_capacity(partCount);
        let mut seen = BTreeSet::new();
        let mut remaining = actualBytes;
        while remaining > 0 {
            let stage = UploadStage::Part {
                index: partIds.len(),
            };
            let fail = |error| UploadWorkflowError::New(stage, Some(&uploadId), &partIds, error);
            let want = usize::try_from(remaining.min(partSize))
                .map_err(|_| fail(Error::InvalidRequest("Invalid chunk length".into())))?;
            let (nextReader, chunk) = ReadUploadChunk(reader, want).await.map_err(fail)?;
            reader = nextReader;
            if chunk.len() != want {
                return Err(fail(Error::InvalidRequest(
                    "Selected upload source shrank before completion".into(),
                )));
            }
            let part = self
                .Parts()
                .Create(&uploadId, FileData::New(ChunkFilename, chunk))
                .await
                .map_err(fail)?;
            if part.id.is_empty() || part.uploadId != uploadId || !seen.insert(part.id.clone()) {
                return Err(fail(Error::InvalidResponse(
                    "Upload part response has incompatible identity",
                )));
            }
            partIds.push(part.id);
            remaining -= want as u64;
        }
        // Detect growth without allowing any undeclared extra local bytes onto the wire.
        let fail = |error| {
            UploadWorkflowError::New(
                UploadStage::Part {
                    index: partIds.len(),
                },
                Some(&uploadId),
                &partIds,
                error,
            )
        };
        let (finalReader, extra) = ReadUploadChunk(reader, 1).await.map_err(fail)?;
        drop(finalReader);
        if !extra.is_empty() {
            return Err(fail(Error::InvalidRequest(
                "Selected upload source grew before completion".into(),
            )));
        }
        let complete = UploadCompleteRequest {
            partIds,
            md5: options.md5,
        };
        let fail = |error| {
            UploadWorkflowError::New(
                UploadStage::Complete,
                Some(&uploadId),
                &complete.partIds,
                error,
            )
        };
        let result = self.Complete(&uploadId, &complete).await.map_err(fail)?;
        if result.id != uploadId || result.status != "completed" {
            return Err(fail(Error::InvalidResponse(
                "Upload completion returned incompatible identity or status",
            )));
        }
        Ok(result)
    }

    pub async fn UploadBytesChunked(
        &self,
        request: &UploadCreateRequest,
        bytes: &[u8],
        options: ChunkUploadOptions,
    ) -> Result<Upload, UploadWorkflowError> {
        let bad = |error| UploadWorkflowError::New(UploadStage::Validate, None, &[], error);
        request.Validate().map_err(bad)?;
        if u64::try_from(bytes.len()).ok() != Some(request.bytes)
            || options.partSize == 0
            || options.partSize > 64 * 1024 * 1024
            || options.maxParts == 0
            || options.maxParts > 10_000
            || bytes.len().div_ceil(options.partSize) > options.maxParts
        {
            return Err(bad(Error::InvalidRequest(
                "Invalid chunk size, count, or declared byte length".into(),
            )));
        }
        let metadataBytes = PartFieldName.len() + ChunkFilename.len() + FallbackMime.len();
        if !bytes.is_empty()
            && bytes
                .len()
                .min(options.partSize)
                .checked_add(metadataBytes)
                .is_none_or(|size| size > self.client.MaxUploadBytes())
        {
            return Err(bad(Error::InvalidRequest(
                "Chunk upload would exceed configured multipart payload limit".into(),
            )));
        }
        let upload = self
            .Create(request)
            .await
            .map_err(|error| UploadWorkflowError::New(UploadStage::Create, None, &[], error))?;
        let uploadId = upload.id;
        if EncodeSegment(&uploadId).is_err()
            || upload.status != "pending"
            || upload.bytes != request.bytes
        {
            return Err(UploadWorkflowError::New(
                UploadStage::Create,
                Some(&uploadId),
                &[],
                Error::InvalidResponse(
                    "Upload create response has incompatible identity, status, or byte count",
                ),
            ));
        }
        let mut partIds = Vec::with_capacity(bytes.len().div_ceil(options.partSize));
        let mut seen = BTreeSet::new();
        for (index, chunk) in bytes.chunks(options.partSize).enumerate() {
            let stage = UploadStage::Part { index };
            let part = self
                .Parts()
                .Create(&uploadId, FileData::New(ChunkFilename, chunk.to_vec()))
                .await
                .map_err(|error| {
                    UploadWorkflowError::New(stage, Some(&uploadId), &partIds, error)
                })?;
            if part.id.is_empty() || part.uploadId != uploadId || !seen.insert(part.id.clone()) {
                return Err(UploadWorkflowError::New(
                    stage,
                    Some(&uploadId),
                    &partIds,
                    Error::InvalidResponse("Upload part response has incompatible identity"),
                ));
            }
            partIds.push(part.id);
        }
        let complete = UploadCompleteRequest {
            partIds,
            md5: options.md5,
        };
        let result = self.Complete(&uploadId, &complete).await.map_err(|error| {
            UploadWorkflowError::New(
                UploadStage::Complete,
                Some(&uploadId),
                &complete.partIds,
                error,
            )
        })?;
        if result.id != uploadId || result.status != "completed" {
            return Err(UploadWorkflowError::New(
                UploadStage::Complete,
                Some(&uploadId),
                &complete.partIds,
                Error::InvalidResponse(
                    "Upload completion returned incompatible identity or status",
                ),
            ));
        }
        Ok(result)
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn UploadCreateAndCompleteWireFields() -> Result<(), serde_json::Error> {
        let request = UploadCreateRequest {
            expiresAfter: Some(ExpiresAfter::FromCreation(3600)),
            ..UploadCreateRequest::New(
                10,
                "fixture.bin",
                "application/octet-stream",
                FilePurpose::Batch,
            )
        };
        assert_eq!(
            serde_json::to_value(&request)?,
            json!({"bytes":10,"filename":"fixture.bin",
            "mime_type":"application/octet-stream","purpose":"batch","expires_after":{"anchor":"created_at","seconds":3600}})
        );
        let complete = UploadCompleteRequest {
            partIds: vec!["second".into(), "first".into()],
            md5: None,
        };
        assert_eq!(
            serde_json::to_value(complete)?,
            json!({"part_ids":["second","first"]})
        );
        Ok(())
    }
}
