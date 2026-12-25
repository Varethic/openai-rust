use crate::Models::{BorrowPairs, CursorPage, CursorQuery, Identified};
use crate::{
    BinaryStream, Client, EncodeSegment, Error, MultipartBody, RawResponse, RequestOptions,
    TransportKind,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;
use tokio::time::{Instant, sleep_until, timeout_at};

fn FileId(id: &str) -> Result<String, Error> {
    if id.is_empty() {
        return Err(Error::InvalidRequest(
            "Expected a non-empty value for `file_id` but received ''".into(),
        ));
    }
    EncodeSegment(id)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilePurpose {
    #[serde(rename = "assistants")]
    Assistants,
    #[serde(rename = "batch")]
    Batch,
    #[serde(rename = "fine-tune")]
    FineTune,
    #[serde(rename = "vision")]
    Vision,
    #[serde(rename = "user_data")]
    UserData,
    #[serde(rename = "evals")]
    Evals,
}

impl FilePurpose {
    pub fn AsStr(self) -> &'static str {
        match self {
            Self::Assistants => "assistants",
            Self::Batch => "batch",
            Self::FineTune => "fine-tune",
            Self::Vision => "vision",
            Self::UserData => "user_data",
            Self::Evals => "evals",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpirationAnchor {
    #[serde(rename = "created_at")]
    CreatedAt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpiresAfter {
    pub anchor: ExpirationAnchor,
    pub seconds: u64,
}

impl ExpiresAfter {
    pub fn FromCreation(seconds: u64) -> Self {
        Self {
            anchor: ExpirationAnchor::CreatedAt,
            seconds,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct FileData {
    pub filename: String,
    pub mimeType: Option<String>,
    pub bytes: Vec<u8>,
}

impl FileData {
    pub fn New(filename: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self {
            filename: filename.into(),
            mimeType: None,
            bytes,
        }
    }

    pub fn WithMimeType(mut self, mimeType: impl Into<String>) -> Self {
        self.mimeType = Some(mimeType.into());
        self
    }
}

impl fmt::Debug for FileData {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("FileData")
            .field("byteCount", &self.bytes.len())
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileCreateRequest {
    pub file: FileData,
    pub purpose: FilePurpose,
    pub expiresAfter: Option<ExpiresAfter>,
}

impl FileCreateRequest {
    pub fn New(file: FileData, purpose: FilePurpose) -> Self {
        Self {
            file,
            purpose,
            expiresAfter: None,
        }
    }

    pub(crate) fn Multipart(self) -> Result<MultipartBody, Error> {
        let mut body = MultipartBody::New().WithText("purpose", self.purpose.AsStr())?;
        if let Some(expiry) = self.expiresAfter {
            body = body
                .WithText("expires_after[anchor]", "created_at")?
                .WithText("expires_after[seconds]", &expiry.seconds.to_string())?;
        }
        body.WithFile(
            "file",
            &self.file.filename,
            self.file
                .mimeType
                .as_deref()
                .or(Some("application/octet-stream")),
            self.file.bytes,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FileObject {
    pub id: String,
    pub object: String,
    pub bytes: u64,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub filename: String,
    pub purpose: String,
    pub status: String,
    #[serde(rename = "expires_at", default)]
    pub expiresAt: Option<i64>,
    #[serde(rename = "status_details", default)]
    pub statusDetails: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for FileObject {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

impl FileObject {
    pub fn IsProcessingTerminal(&self) -> bool {
        matches!(self.status.as_str(), "processed" | "error" | "deleted")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct FileListQuery {
    pub page: CursorQuery,
    pub purpose: Option<String>,
}

impl FileListQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = self.page.Pairs();
        if let Some(purpose) = &self.purpose {
            pairs.push(("purpose".into(), purpose.clone()));
        }
        pairs
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileWaitOptions {
    pub pollInterval: Duration,
    pub maxWait: Duration,
    pub maxPolls: u32,
}

impl Default for FileWaitOptions {
    fn default() -> Self {
        Self {
            pollInterval: Duration::from_secs(5),
            maxWait: Duration::from_secs(1800),
            maxPolls: 1000,
        }
    }
}

pub struct FilesResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Files(&self) -> FilesResource<'_> {
        FilesResource { client: self }
    }
}

impl FilesResource<'_> {
    pub async fn CreateRaw(&self, request: FileCreateRequest) -> Result<RawResponse, Error> {
        let body = request.Multipart()?;
        self.client
            .RequestMultipartRaw(Method::POST, "files", &[], &body)
            .await
    }

    pub async fn OpenCreate(
        &self,
        request: FileCreateRequest,
        options: &crate::RequestOptions,
    ) -> Result<BinaryStream, Error> {
        let body = request.Multipart()?;
        self.client
            .OpenMultipartRawWithOptions(Method::POST, "files", &[], &body, options)
            .await
    }
    pub async fn Create(&self, request: FileCreateRequest) -> Result<FileObject, Error> {
        let body = request.Multipart()?;
        self.client
            .RequestMultipart(Method::POST, "files", &[], &body)
            .await
    }

    pub async fn Retrieve(&self, id: &str) -> Result<FileObject, Error> {
        let path = format!("files/{}", FileId(id)?);
        self.client.Request(Method::GET, &path, &[], None).await
    }

    pub async fn List(&self, query: &FileListQuery) -> Result<CursorPage<FileObject>, Error> {
        let pairs = query.Pairs();
        self.client
            .Request(Method::GET, "files", &BorrowPairs(&pairs), None)
            .await
    }

    pub async fn Delete(&self, id: &str) -> Result<FileDeleted, Error> {
        let path = format!("files/{}", FileId(id)?);
        self.client.Request(Method::DELETE, &path, &[], None).await
    }

    pub async fn Content(&self, id: &str) -> Result<RawResponse, Error> {
        let path = format!("files/{}/content", FileId(id)?);
        self.client
            .RequestBinary(Method::GET, &path, &[], None)
            .await
    }

    pub async fn OpenContent(&self, id: &str) -> Result<BinaryStream, Error> {
        let path = format!("files/{}/content", FileId(id)?);
        self.client.OpenBinary(Method::GET, &path, &[], None).await
    }

    #[deprecated(note = "Use Content or OpenContent for byte-accurate file data")]
    pub async fn RetrieveContent(&self, id: &str) -> Result<String, Error> {
        let content = self.LegacyContentRaw(id).await?;
        Ok(String::from_utf8_lossy(content.Body()).into_owned())
    }
    async fn LegacyContentRaw(&self, id: &str) -> Result<RawResponse, Error> {
        self.client
            .ReportDeprecation("client.files.retrieve_content");
        let path = format!("files/{}/content", FileId(id)?);
        self.client.RequestRaw(Method::GET, &path, &[], None).await
    }
    #[deprecated(note = "Use Content or OpenContent for byte-accurate file data")]
    pub async fn RetrieveContentRaw(&self, id: &str) -> Result<RawResponse, Error> {
        self.LegacyContentRaw(id).await
    }
    #[deprecated(note = "Use Content or OpenContent for byte-accurate file data")]
    pub async fn OpenRetrieveContent(&self, id: &str) -> Result<BinaryStream, Error> {
        self.client
            .ReportDeprecation("client.files.retrieve_content");
        let path = format!("files/{}/content", FileId(id)?);
        self.client
            .OpenRawWithOptions(Method::GET, &path, &[], None, &RequestOptions::New())
            .await
    }

    pub async fn WaitForProcessing(
        &self,
        id: &str,
        options: FileWaitOptions,
    ) -> Result<FileObject, Error> {
        self.WaitForProcessingObserved(id, options, |_| {}).await
    }

    // Observe each selected bounded sleep, not a terminal result or failed retrieval.
    // A caller callback cannot widen this operation's monotonic timeout.
    pub async fn WaitForProcessingObserved(
        &self,
        id: &str,
        options: FileWaitOptions,
        mut observe: impl FnMut(Duration),
    ) -> Result<FileObject, Error> {
        if options.maxPolls == 0
            || options.maxPolls > 100_000
            || options.maxWait.is_zero()
            || options.maxWait > Duration::from_secs(86_400)
        {
            return Err(Error::InvalidRequest("Invalid file polling bounds".into()));
        }
        FileId(id)?;
        let deadline = Instant::now()
            .checked_add(options.maxWait)
            .ok_or_else(|| Error::InvalidRequest("Invalid file processing deadline".into()))?;
        for counter in 0..options.maxPolls {
            let file = timeout_at(deadline, self.Retrieve(id))
                .await
                .map_err(|_| Error::Transport(TransportKind::Timeout))??;
            if file.id != id {
                return Err(Error::InvalidResponse(
                    "File polling returned a different file ID",
                ));
            }
            if file.IsProcessingTerminal() {
                return Ok(file);
            }
            if counter + 1 == options.maxPolls || Instant::now() >= deadline {
                break;
            }
            let now = Instant::now();
            let wake = now
                .checked_add(options.pollInterval)
                .unwrap_or(deadline)
                .min(deadline);
            observe(wake.saturating_duration_since(now));
            sleep_until(wake).await;
            if Instant::now() >= deadline {
                break;
            }
        }
        Err(Error::Transport(TransportKind::Timeout))
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn FilePurposeAndExpiryWireNames() -> Result<(), serde_json::Error> {
        assert_eq!(serde_json::to_value(FilePurpose::FineTune)?, "fine-tune");
        assert_eq!(serde_json::to_value(FilePurpose::UserData)?, "user_data");
        assert_eq!(
            serde_json::to_value(ExpiresAfter::FromCreation(3600))?,
            json!({"anchor":"created_at","seconds":3600})
        );
        Ok(())
    }

    #[test]
    fn FileDebugDoesNotLeakBytesOrFilename() {
        let file = FileData::New("private-name", b"private-bytes".to_vec());
        let display = format!("{file:?}");
        assert!(!display.contains("private"));
        assert!(display.contains("13"));
    }
}
