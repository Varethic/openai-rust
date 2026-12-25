use crate::Files::{ExpiresAfter, FileData, FileObject, FilePurpose};
use crate::{
    BinaryStream, Client, EncodeSegment, Error, MultipartBody, RawResponse, RequestOptions,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

const PartFieldName: &str = "data";
const ChunkFilename: &str = "upload";
const FallbackMime: &str = "application/octet-stream";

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
        self.CreateRaw(uploadId, data).await?.Parse()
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
