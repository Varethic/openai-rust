use crate::Files::ExpiresAfter;
use crate::Models::{BorrowPairs, CursorPage, Identified, Metadata, Optional};
use crate::{Client, EncodeSegment, Error};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatchEndpoint {
    #[serde(rename = "/v1/responses")]
    Responses,
    #[serde(rename = "/v1/chat/completions")]
    ChatCompletions,
    #[serde(rename = "/v1/embeddings")]
    Embeddings,
    #[serde(rename = "/v1/completions")]
    Completions,
    #[serde(rename = "/v1/moderations")]
    Moderations,
    #[serde(rename = "/v1/images/generations")]
    ImageGenerations,
    #[serde(rename = "/v1/images/edits")]
    ImageEdits,
    #[serde(rename = "/v1/videos")]
    Videos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BatchCompletionWindow {
    #[serde(rename = "24h")]
    Hours24,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BatchCreateRequest {
    #[serde(rename = "input_file_id")]
    pub inputFileId: String,
    pub endpoint: BatchEndpoint,
    #[serde(rename = "completion_window")]
    pub completionWindow: BatchCompletionWindow,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Metadata>,
    #[serde(
        rename = "output_expires_after",
        skip_serializing_if = "Option::is_none"
    )]
    pub outputExpiresAfter: Option<ExpiresAfter>,
}

impl BatchCreateRequest {
    pub fn New(inputFileId: impl Into<String>, endpoint: BatchEndpoint) -> Self {
        Self {
            inputFileId: inputFileId.into(),
            endpoint,
            completionWindow: BatchCompletionWindow::Hours24,
            metadata: Optional::Missing,
            outputExpiresAfter: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchError {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub line: Option<i64>,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub param: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchErrors {
    #[serde(default)]
    pub data: Option<Vec<BatchError>>,
    #[serde(default)]
    pub object: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchRequestCounts {
    pub completed: u64,
    pub failed: u64,
    pub total: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchInputTokenDetails {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchOutputTokenDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: u64,
    #[serde(rename = "output_tokens")]
    pub outputTokens: u64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: u64,
    #[serde(rename = "input_tokens_details", default)]
    pub inputTokensDetails: Option<BatchInputTokenDetails>,
    #[serde(rename = "output_tokens_details", default)]
    pub outputTokensDetails: Option<BatchOutputTokenDetails>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Batch {
    pub id: String,
    pub object: String,
    pub endpoint: String,
    #[serde(rename = "input_file_id")]
    pub inputFileId: String,
    #[serde(rename = "completion_window")]
    pub completionWindow: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub status: String,
    #[serde(rename = "cancelled_at", default)]
    pub cancelledAt: Option<i64>,
    #[serde(rename = "cancelling_at", default)]
    pub cancellingAt: Option<i64>,
    #[serde(rename = "completed_at", default)]
    pub completedAt: Option<i64>,
    #[serde(rename = "error_file_id", default)]
    pub errorFileId: Option<String>,
    #[serde(default)]
    pub errors: Option<BatchErrors>,
    #[serde(rename = "expired_at", default)]
    pub expiredAt: Option<i64>,
    #[serde(rename = "expires_at", default)]
    pub expiresAt: Option<i64>,
    #[serde(rename = "failed_at", default)]
    pub failedAt: Option<i64>,
    #[serde(rename = "finalizing_at", default)]
    pub finalizingAt: Option<i64>,
    #[serde(rename = "in_progress_at", default)]
    pub inProgressAt: Option<i64>,
    #[serde(default)]
    pub metadata: Option<Metadata>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(rename = "output_file_id", default)]
    pub outputFileId: Option<String>,
    #[serde(rename = "request_counts", default)]
    pub requestCounts: Option<BatchRequestCounts>,
    #[serde(default)]
    pub usage: Option<BatchUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for Batch {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct BatchListQuery {
    pub after: Option<String>,
    pub limit: Option<u32>,
}

impl BatchListQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(after) = &self.after {
            pairs.push(("after".into(), after.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit".into(), limit.to_string()));
        }
        pairs
    }
}

pub struct BatchesResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Batches(&self) -> BatchesResource<'_> {
        BatchesResource { client: self }
    }
}

impl BatchesResource<'_> {
    pub async fn Create(&self, request: &BatchCreateRequest) -> Result<Batch, Error> {
        if request.inputFileId.trim().is_empty() {
            return Err(Error::InvalidRequest(
                "Input file ID must not be empty".into(),
            ));
        }
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, "batches", &[], Some(&body))
            .await
    }

    pub async fn Retrieve(&self, id: &str) -> Result<Batch, Error> {
        let path = format!("batches/{}", EncodeSegment(id)?);
        self.client.Request(Method::GET, &path, &[], None).await
    }

    pub async fn List(&self, query: &BatchListQuery) -> Result<CursorPage<Batch>, Error> {
        let pairs = query.Pairs();
        self.client
            .Request(Method::GET, "batches", &BorrowPairs(&pairs), None)
            .await
    }

    pub async fn Cancel(&self, id: &str) -> Result<Batch, Error> {
        let path = format!("batches/{}/cancel", EncodeSegment(id)?);
        self.client.Request(Method::POST, &path, &[], None).await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn BatchRequestAliasesAndMetadataNull() -> Result<(), serde_json::Error> {
        let request = BatchCreateRequest {
            metadata: Optional::Null,
            outputExpiresAfter: Some(ExpiresAfter::FromCreation(3600)),
            ..BatchCreateRequest::New("file_fixture", BatchEndpoint::Responses)
        };
        assert_eq!(
            serde_json::to_value(request)?,
            json!({
                "input_file_id":"file_fixture","endpoint":"/v1/responses","completion_window":"24h",
                "metadata":null,"output_expires_after":{"anchor":"created_at","seconds":3600}
            })
        );
        Ok(())
    }
}
