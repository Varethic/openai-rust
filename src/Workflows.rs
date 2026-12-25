//! Bounded explicit polling and upload workflows. No background tasks survive a completed helper.
use crate::ExtraResources::{GenVideo, GenVideoStatusLiteral, GenVideosResource};
use crate::Files::{FileCreateRequest, FileData, FilePurpose};
use crate::Models::Optional;
use crate::SpecialResources::VideoCreateRequest;
use crate::VectorStores::{
    ChunkingStrategy, VectorAttributes, VectorFileBatchCreateRequest, VectorFileBatchesResource,
    VectorFileCreateRequest, VectorFilesResource, VectorStoreFile, VectorStoreFileBatch,
};
use crate::{Client, EncodeSegment, Error, RawResponse, RequestOptions, RunBounded, TransportKind};
use reqwest::Method;
use serde::de::DeserializeOwned;
use std::{fmt, time::Duration};
use tokio::time::{Instant, sleep};

#[derive(Clone, Copy, Debug)]
pub struct PollOptions {
    pub interval: Option<Duration>,
    pub maxWait: Option<Duration>,
    pub maxAttempts: u32,
}
impl Default for PollOptions {
    fn default() -> Self {
        Self {
            interval: None,
            maxWait: None,
            maxAttempts: 1000,
        }
    }
}
impl PollOptions {
    pub fn Validate(&self) -> Result<(), Error> {
        if self.maxAttempts == 0
            || self.maxAttempts > 10_000
            || self.maxWait.is_some_and(|v| v > Duration::from_secs(86400))
            || self.interval.is_some_and(|v| {
                v > Duration::from_secs(86400) || !v.subsec_nanos().is_multiple_of(1_000_000)
            })
        {
            return Err(Error::InvalidRequest(
                "Invalid polling limits or non-millisecond interval".into(),
            ));
        }
        Ok(())
    }
    fn Headers(&self, base: RequestOptions) -> Result<RequestOptions, Error> {
        let mut headers = base.WithDefaultHeader("X-Stainless-Poll-Helper", "true")?;
        if let Some(interval) = self.interval {
            headers = headers.WithHeader(
                "X-Stainless-Custom-Poll-Interval",
                &interval.as_millis().to_string(),
            )?;
        }
        Ok(headers)
    }
}
fn Hint(raw: &RawResponse) -> Result<Duration, Error> {
    let Some(value) = raw.Headers().get("openai-poll-after-ms") else {
        return Ok(Duration::from_millis(1000));
    };
    let ms = value
        .to_str()
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|n| *n <= 86_400_000)
        .ok_or(Error::InvalidResponse("Invalid poll-after interval"))?;
    Ok(Duration::from_millis(ms))
}
fn CheckWait(deadline: Option<Instant>) -> Result<Option<Duration>, Error> {
    deadline
        .map(|d| {
            let remain = d.saturating_duration_since(Instant::now());
            if remain.is_zero() {
                Err(Error::Transport(TransportKind::Timeout))
            } else {
                Ok(remain)
            }
        })
        .transpose()
}
/// Deadline starts at polling, not an earlier upload or create call. A terminal
/// response already received is returned even if the in-flight request took the
/// poll clock past its deadline. Pending responses cannot trigger a new request
/// after expiry. The first server poll hint is latched.
pub(crate) async fn PollRaw<T: DeserializeOwned>(
    client: &Client,
    path: &str,
    options: PollOptions,
    pending: impl Fn(&T) -> bool,
) -> Result<T, Error> {
    PollRawWithOptions(client, path, options, RequestOptions::New(), |value| {
        Ok(pending(value))
    })
    .await
}
/// Shared bounded native poll engine, retaining validated caller header/timeout
/// overrides and allowing per-response identity validation before the next GET.
pub(crate) async fn PollRawWithOptions<T: DeserializeOwned>(
    client: &Client,
    path: &str,
    options: PollOptions,
    request: RequestOptions,
    pending: impl Fn(&T) -> Result<bool, Error>,
) -> Result<T, Error> {
    PollRawObserved(client, path, &[], options, request, pending, |_| {}).await
}

/// Shared engine with a caller-controlled, synchronous delay observer.
/// The same actual sleep still happens; observation cannot choose or bypass it.
pub(crate) async fn PollRawObserved<T: DeserializeOwned>(
    client: &Client,
    path: &str,
    query: &[(&str, &str)],
    options: PollOptions,
    request: RequestOptions,
    pending: impl Fn(&T) -> Result<bool, Error>,
    mut onDelay: impl FnMut(Duration),
) -> Result<T, Error> {
    options.Validate()?;
    let deadline = options.maxWait.map(|wait| Instant::now() + wait);
    let headers = options.Headers(request)?;
    let mut interval = options.interval;
    for attempt in 0..options.maxAttempts {
        CheckWait(deadline)?;
        let raw = client
            .RequestRawWithOptions(Method::GET, path, query, None, &headers)
            .await?;
        let value: T = raw.Parse()?;
        if !pending(&value)? {
            return Ok(value);
        }
        let remaining = CheckWait(deadline)?;
        if attempt + 1 == options.maxAttempts {
            return Err(Error::Pagination("Polling attempt limit reached"));
        }
        let delay = match interval {
            Some(value) => value,
            None => {
                let suggested = Hint(&raw)?;
                interval = Some(suggested);
                suggested
            }
        };
        let delay = remaining.map_or(delay, |remain| delay.min(remain));
        onDelay(delay);
        sleep(delay).await;
    }
    Err(Error::Pagination("Polling attempt limit reached"))
}
fn StorePath(storeId: &str) -> Result<String, Error> {
    Ok(format!("vector_stores/{}", EncodeSegment(storeId)?))
}
fn FilePath(storeId: &str, fileId: &str) -> Result<String, Error> {
    Ok(format!(
        "{}/files/{}",
        StorePath(storeId)?,
        EncodeSegment(fileId)?
    ))
}
fn BatchPath(storeId: &str, batchId: &str) -> Result<String, Error> {
    Ok(format!(
        "{}/file_batches/{}",
        StorePath(storeId)?,
        EncodeSegment(batchId)?
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VectorWorkflowStage {
    Validate,
    Upload,
    Attach,
    Poll,
}
pub struct VectorWorkflowError {
    pub stage: VectorWorkflowStage,
    pub confirmedFileIds: Vec<String>,
    pub batchId: Option<String>,
    pub error: Error,
}
impl fmt::Debug for VectorWorkflowError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("VectorWorkflowError")
            .field("stage", &self.stage)
            .field("confirmedCount", &self.confirmedFileIds.len())
            .field("hasBatch", &self.batchId.is_some())
            .field("error", &self.error)
            .finish()
    }
}
impl fmt::Display for VectorWorkflowError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "Vector workflow {:?} failed: {}",
            self.stage, self.error
        )
    }
}
impl std::error::Error for VectorWorkflowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}
fn Failure(
    stage: VectorWorkflowStage,
    confirmed: Vec<String>,
    batchId: Option<String>,
    error: Error,
) -> VectorWorkflowError {
    VectorWorkflowError {
        stage,
        confirmedFileIds: confirmed,
        batchId,
        error,
    }
}
fn ValidateId(id: &str) -> Result<(), Error> {
    EncodeSegment(id).map(|_| ())
}
fn ValidateBatch(request: &VectorFileBatchCreateRequest) -> Result<(), Error> {
    let ids = match (&request.fileIds, &request.files) {
        (Some(ids), None) => ids.iter().map(String::as_str).collect::<Vec<_>>(),
        (None, Some(files)) => files.iter().map(|f| f.fileId.as_str()).collect(),
        _ => {
            return Err(Error::InvalidRequest(
                "Provide exactly one file batch input".into(),
            ));
        }
    };
    if ids.is_empty() || ids.len() > 2000 {
        return Err(Error::InvalidRequest("Invalid file batch size".into()));
    }
    for id in ids {
        ValidateId(id)?;
    }
    Ok(())
}
#[derive(Clone, Debug)]
pub struct VectorUploadAndPollRequest {
    pub file: FileData,
    pub attributes: Optional<VectorAttributes>,
    pub chunkingStrategy: Option<ChunkingStrategy>,
}
#[derive(Clone, Debug)]
pub struct VectorBatchUploadRequest {
    pub files: Vec<FileData>,
    pub existingFileIds: Vec<String>,
    pub maxConcurrency: usize,
    pub chunkingStrategy: Option<ChunkingStrategy>,
}
impl VectorFilesResource<'_> {
    pub async fn Poll(
        &self,
        storeId: &str,
        fileId: &str,
        options: PollOptions,
    ) -> Result<VectorStoreFile, Error> {
        PollRaw(
            self.client,
            &FilePath(storeId, fileId)?,
            options,
            |file: &VectorStoreFile| file.status == "in_progress",
        )
        .await
    }
    pub async fn CreateAndPoll(
        &self,
        storeId: &str,
        request: &VectorFileCreateRequest,
        poll: PollOptions,
    ) -> Result<VectorStoreFile, Error> {
        self.CreateAndPollWithOptions(storeId, request, poll, &RequestOptions::New())
            .await
    }
    pub async fn CreateAndPollWithOptions(
        &self,
        storeId: &str,
        request: &VectorFileCreateRequest,
        poll: PollOptions,
        create: &RequestOptions,
    ) -> Result<VectorStoreFile, Error> {
        poll.Validate()?;
        ValidateId(&request.fileId)?;
        let path = format!("{}/files", StorePath(storeId)?);
        let body = serde_json::to_value(request)?;
        let attached: VectorStoreFile = self
            .client
            .RequestWithOptions(Method::POST, &path, &[], Some(&body), create)
            .await?;
        if attached.id != request.fileId || attached.vectorStoreId != storeId {
            return Err(Error::InvalidResponse(
                "Vector attachment identity mismatch",
            ));
        }
        self.Poll(storeId, &request.fileId, poll).await
    }
    pub async fn Upload(
        &self,
        storeId: &str,
        file: FileData,
        chunkingStrategy: Option<ChunkingStrategy>,
    ) -> Result<VectorStoreFile, VectorWorkflowError> {
        ValidateId(storeId).map_err(|e| Failure(VectorWorkflowStage::Validate, vec![], None, e))?;
        let uploaded = self
            .client
            .Files()
            .Create(FileCreateRequest::New(file, FilePurpose::Assistants))
            .await
            .map_err(|e| Failure(VectorWorkflowStage::Upload, vec![], None, e))?;
        ValidateId(&uploaded.id)
            .map_err(|e| Failure(VectorWorkflowStage::Upload, vec![], None, e))?;
        let mut request = VectorFileCreateRequest::New(&uploaded.id);
        request.chunkingStrategy = chunkingStrategy;
        let attached = self.Create(storeId, &request).await.map_err(|e| {
            Failure(
                VectorWorkflowStage::Attach,
                vec![uploaded.id.clone()],
                None,
                e,
            )
        })?;
        if attached.id != uploaded.id || attached.vectorStoreId != storeId {
            return Err(Failure(
                VectorWorkflowStage::Attach,
                vec![uploaded.id],
                None,
                Error::InvalidResponse("Vector attachment identity mismatch"),
            ));
        }
        Ok(attached)
    }
    pub async fn UploadAndPoll(
        &self,
        storeId: &str,
        request: VectorUploadAndPollRequest,
        poll: PollOptions,
    ) -> Result<VectorStoreFile, VectorWorkflowError> {
        poll.Validate()
            .and_then(|_| ValidateId(storeId))
            .map_err(|e| Failure(VectorWorkflowStage::Validate, vec![], None, e))?;
        let uploaded = self
            .client
            .Files()
            .Create(FileCreateRequest::New(
                request.file,
                FilePurpose::Assistants,
            ))
            .await
            .map_err(|e| Failure(VectorWorkflowStage::Upload, vec![], None, e))?;
        ValidateId(&uploaded.id)
            .map_err(|e| Failure(VectorWorkflowStage::Upload, vec![], None, e))?;
        let attach = VectorFileCreateRequest {
            fileId: uploaded.id.clone(),
            attributes: request.attributes,
            chunkingStrategy: request.chunkingStrategy,
        };
        let attached = self.Create(storeId, &attach).await.map_err(|e| {
            Failure(
                VectorWorkflowStage::Attach,
                vec![uploaded.id.clone()],
                None,
                e,
            )
        })?;
        if attached.id != uploaded.id || attached.vectorStoreId != storeId {
            return Err(Failure(
                VectorWorkflowStage::Attach,
                vec![uploaded.id],
                None,
                Error::InvalidResponse("Vector attachment identity mismatch"),
            ));
        }
        self.Poll(storeId, &uploaded.id, poll)
            .await
            .map_err(|e| Failure(VectorWorkflowStage::Poll, vec![uploaded.id], None, e))
    }
}
impl VectorFileBatchesResource<'_> {
    pub async fn Poll(
        &self,
        storeId: &str,
        batchId: &str,
        options: PollOptions,
    ) -> Result<VectorStoreFileBatch, Error> {
        PollRaw(
            self.client,
            &BatchPath(storeId, batchId)?,
            options,
            |batch: &VectorStoreFileBatch| batch.fileCounts.inProgress > 0,
        )
        .await
    }
    pub async fn CreateAndPoll(
        &self,
        storeId: &str,
        request: &VectorFileBatchCreateRequest,
        poll: PollOptions,
    ) -> Result<VectorStoreFileBatch, Error> {
        self.CreateAndPollWithOptions(storeId, request, poll, &RequestOptions::New())
            .await
    }
    pub async fn CreateAndPollWithOptions(
        &self,
        storeId: &str,
        request: &VectorFileBatchCreateRequest,
        poll: PollOptions,
        create: &RequestOptions,
    ) -> Result<VectorStoreFileBatch, Error> {
        poll.Validate()?;
        ValidateBatch(request)?;
        let path = format!("{}/file_batches", StorePath(storeId)?);
        let body = serde_json::to_value(request)?;
        let batch: VectorStoreFileBatch = self
            .client
            .RequestWithOptions(Method::POST, &path, &[], Some(&body), create)
            .await?;
        if batch.vectorStoreId != storeId {
            return Err(Error::InvalidResponse("Vector batch store mismatch"));
        }
        self.Poll(storeId, &batch.id, poll).await
    }
    pub async fn UploadAndPoll(
        &self,
        storeId: &str,
        request: VectorBatchUploadRequest,
        poll: PollOptions,
    ) -> Result<VectorStoreFileBatch, VectorWorkflowError> {
        let validation = (|| {
            poll.Validate()?;
            ValidateId(storeId)?;
            if request.maxConcurrency == 0
                || request.maxConcurrency > 1024
                || request
                    .files
                    .len()
                    .saturating_add(request.existingFileIds.len())
                    > 2000
                || request.files.is_empty() && request.existingFileIds.is_empty()
            {
                return Err(Error::InvalidRequest("Invalid upload batch bounds".into()));
            }
            for id in &request.existingFileIds {
                ValidateId(id)?;
            }
            Ok(())
        })();
        validation.map_err(|e| Failure(VectorWorkflowStage::Validate, vec![], None, e))?;
        let client = self.client;
        let results = RunBounded(request.files, request.maxConcurrency, |file| async move {
            client
                .Files()
                .Create(FileCreateRequest::New(file, FilePurpose::Assistants))
                .await
        })
        .await
        .map_err(|e| Failure(VectorWorkflowStage::Validate, vec![], None, e))?;
        let mut confirmed = vec![];
        let mut firstError = None;
        for result in results {
            match result {
                Ok(file) => match ValidateId(&file.id) {
                    Ok(()) => confirmed.push(file.id),
                    Err(e) => {
                        firstError.get_or_insert(e);
                    }
                },
                Err(e) => {
                    firstError.get_or_insert(e);
                }
            }
        }
        if let Some(error) = firstError {
            return Err(Failure(VectorWorkflowStage::Upload, confirmed, None, error));
        }
        let mut ids = request.existingFileIds;
        ids.extend(confirmed.iter().cloned());
        let create = VectorFileBatchCreateRequest {
            fileIds: Some(ids),
            chunkingStrategy: request.chunkingStrategy,
            ..Default::default()
        };
        let batch = self
            .Create(storeId, &create)
            .await
            .map_err(|e| Failure(VectorWorkflowStage::Attach, confirmed.clone(), None, e))?;
        if batch.vectorStoreId != storeId {
            return Err(Failure(
                VectorWorkflowStage::Attach,
                confirmed,
                Some(batch.id),
                Error::InvalidResponse("Vector batch store mismatch"),
            ));
        }
        self.Poll(storeId, &batch.id, poll)
            .await
            .map_err(|e| Failure(VectorWorkflowStage::Poll, confirmed, Some(batch.id), e))
    }
}
impl GenVideosResource<'_> {
    pub async fn Poll(&self, videoId: &str, options: PollOptions) -> Result<GenVideo, Error> {
        self.client.ReportDeprecation("client.videos.poll");
        let path = format!("videos/{}", EncodeSegment(videoId)?);
        PollRaw(self.client, &path, options, |video: &GenVideo| {
            matches!(
                video.status,
                GenVideoStatusLiteral::Queued | GenVideoStatusLiteral::InProgress
            )
        })
        .await
    }
    pub async fn CreateAndPoll(
        &self,
        request: &VideoCreateRequest,
        poll: PollOptions,
    ) -> Result<GenVideo, Error> {
        self.CreateAndPollWithOptions(request, poll, RequestOptions::New())
            .await
    }
    pub async fn CreateAndPollWithOptions(
        &self,
        request: &VideoCreateRequest,
        poll: PollOptions,
        create: RequestOptions,
    ) -> Result<GenVideo, Error> {
        self.client
            .ReportDeprecation("client.videos.create_and_poll");
        poll.Validate()?;
        let video = self
            .PrepareCreate(request)?
            .WithOptions(create)
            .Send(self.client)
            .await?;
        self.Poll(&video.id, poll).await
    }
}
