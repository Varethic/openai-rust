use crate::Models::{BorrowPairs, CursorPage, CursorQuery, Identified, Metadata, Optional};
use crate::{Client, EncodeSegment, Error, SseStream};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResponseInput {
    Text(String),
    Items(Vec<ResponseInputItem>),
}

impl From<&str> for ResponseInput {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for ResponseInput {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ResponseRole {
    User,
    Assistant,
    System,
    Developer,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResponseInputContent {
    Text(String),
    Parts(Vec<ResponseInputPart>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ResponseInputPart {
    #[serde(rename = "input_text")]
    Text {
        text: String,
        #[serde(
            rename = "prompt_cache_breakpoint",
            skip_serializing_if = "Option::is_none"
        )]
        cacheBreakpoint: Option<Value>,
    },
    #[serde(rename = "input_image")]
    Image {
        detail: String,
        #[serde(
            rename = "image_url",
            default,
            skip_serializing_if = "Optional::IsMissing"
        )]
        imageUrl: Optional<String>,
        #[serde(
            rename = "file_id",
            default,
            skip_serializing_if = "Optional::IsMissing"
        )]
        fileId: Optional<String>,
        #[serde(
            rename = "prompt_cache_breakpoint",
            skip_serializing_if = "Option::is_none"
        )]
        cacheBreakpoint: Option<Value>,
    },
    #[serde(rename = "input_file")]
    File {
        #[serde(skip_serializing_if = "Option::is_none")]
        detail: Option<String>,
        #[serde(rename = "file_data", skip_serializing_if = "Option::is_none")]
        fileData: Option<String>,
        #[serde(
            rename = "file_id",
            default,
            skip_serializing_if = "Optional::IsMissing"
        )]
        fileId: Optional<String>,
        #[serde(rename = "file_url", skip_serializing_if = "Option::is_none")]
        fileUrl: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        filename: Option<String>,
        #[serde(
            rename = "prompt_cache_breakpoint",
            skip_serializing_if = "Option::is_none"
        )]
        cacheBreakpoint: Option<Value>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum KnownResponseInputItem {
    #[serde(rename = "message")]
    Message {
        role: ResponseRole,
        content: ResponseInputContent,
        #[serde(skip_serializing_if = "Option::is_none")]
        phase: Option<String>,
    },
    #[serde(rename = "function_call_output")]
    FunctionOutput {
        #[serde(rename = "call_id")]
        callId: String,
        output: Value,
        #[serde(skip_serializing_if = "Option::is_none")]
        id: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        status: Option<String>,
    },
    #[serde(rename = "item_reference")]
    Reference { id: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResponseInputItem {
    Known(KnownResponseInputItem),
    Raw(Value),
}

impl ResponseInputItem {
    pub fn Message(role: ResponseRole, text: impl Into<String>) -> Self {
        Self::Known(KnownResponseInputItem::Message {
            role,
            content: ResponseInputContent::Text(text.into()),
            phase: None,
        })
    }

    pub fn FunctionOutput(callId: impl Into<String>, output: Value) -> Self {
        Self::Known(KnownResponseInputItem::FunctionOutput {
            callId: callId.into(),
            output,
            id: None,
            status: None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum KnownResponseTool {
    #[serde(rename = "function")]
    Function {
        name: String,
        parameters: Option<Value>,
        strict: Option<bool>,
        #[serde(default, skip_serializing_if = "Optional::IsMissing")]
        description: Optional<String>,
        #[serde(rename = "async", skip_serializing_if = "Option::is_none")]
        asynchronous: Option<bool>,
        #[serde(
            rename = "allowed_callers",
            default,
            skip_serializing_if = "Optional::IsMissing"
        )]
        allowedCallers: Optional<Vec<String>>,
        #[serde(rename = "defer_loading", skip_serializing_if = "Option::is_none")]
        deferLoading: Option<bool>,
        #[serde(
            rename = "output_schema",
            default,
            skip_serializing_if = "Optional::IsMissing"
        )]
        outputSchema: Optional<Value>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResponseTool {
    Known(KnownResponseTool),
    Raw(Value),
}

impl ResponseTool {
    pub fn Function(
        name: impl Into<String>,
        parameters: Option<Value>,
        strict: Option<bool>,
    ) -> Self {
        Self::Known(KnownResponseTool::Function {
            name: name.into(),
            parameters,
            strict,
            description: Optional::Missing,
            asynchronous: None,
            allowedCallers: Optional::Missing,
            deferLoading: None,
            outputSchema: Optional::Missing,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ReasoningOptions {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(
        rename = "generate_summary",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub generateSummary: Optional<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ResponseTextFormat {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "json_object")]
    JsonObject,
    #[serde(rename = "json_schema")]
    JsonSchema {
        name: String,
        schema: Value,
        #[serde(default, skip_serializing_if = "Optional::IsMissing")]
        strict: Optional<bool>,
        #[serde(skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ResponseTextConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<ResponseTextFormat>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ResponseStreamOptions {
    #[serde(
        rename = "include_obfuscation",
        skip_serializing_if = "Option::is_none"
    )]
    pub includeObfuscation: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ResponseCreateRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input: Option<ResponseInput>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Metadata>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include: Optional<Vec<String>>,
    #[serde(
        rename = "max_output_tokens",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub maxOutputTokens: Optional<u64>,
    #[serde(
        rename = "max_tool_calls",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub maxToolCalls: Optional<u64>,
    #[serde(
        rename = "parallel_tool_calls",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub parallelToolCalls: Optional<bool>,
    #[serde(
        rename = "previous_response_id",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub previousResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Value>,
    #[serde(
        rename = "prompt_cache_key",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub promptCacheKey: Optional<String>,
    #[serde(
        rename = "prompt_cache_retention",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub promptCacheRetention: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<ReasoningOptions>,
    #[serde(
        rename = "safety_identifier",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        rename = "service_tier",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub serviceTier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(
        rename = "stream_options",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub streamOptions: Optional<ResponseStreamOptions>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<ResponseTextConfig>,
    #[serde(rename = "tool_choice", skip_serializing_if = "Option::is_none")]
    pub toolChoice: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ResponseTool>>,
    #[serde(
        rename = "top_logprobs",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub topLogprobs: Optional<u32>,
    #[serde(rename = "top_p", default, skip_serializing_if = "Optional::IsMissing")]
    pub topP: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(rename = "access_programs", skip_serializing_if = "Option::is_none")]
    pub accessPrograms: Option<Value>,
    #[serde(rename = "background_options", skip_serializing_if = "Option::is_none")]
    pub backgroundOptions: Option<Value>,
    #[serde(
        rename = "context_management",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub contextManagement: Optional<Vec<Value>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Value>,
    #[serde(
        rename = "prompt_cache_options",
        skip_serializing_if = "Option::is_none"
    )]
    pub promptCacheOptions: Option<Value>,
    #[serde(
        rename = "storage_routing",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub storageRouting: Optional<Value>,
}

impl ResponseCreateRequest {
    pub fn New(model: impl Into<String>, input: impl Into<ResponseInput>) -> Self {
        Self {
            model: Some(model.into()),
            input: Some(input.into()),
            ..Self::default()
        }
    }

    pub(crate) fn Body(&self, streaming: bool) -> Result<Value, Error> {
        if self
            .model
            .as_deref()
            .is_some_and(|model| model.trim().is_empty())
        {
            return Err(Error::InvalidRequest("Model must not be empty".into()));
        }
        for value in [&self.temperature, &self.topP] {
            if value.AsValue().is_some_and(|number| !number.is_finite()) {
                return Err(Error::InvalidRequest(
                    "Sampling values must be finite".into(),
                ));
            }
        }
        let mut body = serde_json::to_value(self)?;
        if streaming {
            let fields = body
                .as_object_mut()
                .ok_or_else(|| Error::InvalidRequest("Expected a request object".into()))?;
            fields.insert("stream".into(), Value::Bool(true));
        }
        Ok(body)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseContent {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub refusal: Option<String>,
    #[serde(default)]
    pub annotations: Vec<Value>,
    #[serde(default)]
    pub logprobs: Option<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResponseItemContent {
    Parts(Vec<ResponseContent>),
    Text(String),
    Raw(Value),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseItem {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub content: Option<ResponseItemContent>,
    #[serde(rename = "call_id", default)]
    pub callId: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arguments: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for ResponseItem {
    fn Id(&self) -> Option<&str> {
        self.id.as_deref()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseInputTokenDetails {
    #[serde(rename = "cached_tokens", default)]
    pub cachedTokens: u64,
    #[serde(rename = "cache_write_tokens", default)]
    pub cacheWriteTokens: u64,
    #[serde(rename = "cache_write_tokens_details", default)]
    pub cacheWriteTokensDetails: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseOutputTokenDetails {
    #[serde(rename = "reasoning_tokens", default)]
    pub reasoningTokens: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: u64,
    #[serde(rename = "output_tokens")]
    pub outputTokens: u64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: u64,
    #[serde(rename = "input_tokens_details", default)]
    pub inputTokensDetails: Option<ResponseInputTokenDetails>,
    #[serde(rename = "output_tokens_details", default)]
    pub outputTokensDetails: Option<ResponseOutputTokenDetails>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseError {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub id: String,
    pub object: String,
    #[serde(rename = "created_at")]
    pub createdAt: f64,
    pub model: String,
    pub output: Vec<ResponseItem>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub error: Option<ResponseError>,
    #[serde(rename = "incomplete_details", default)]
    pub incompleteDetails: Option<Value>,
    #[serde(default)]
    pub instructions: Option<Value>,
    #[serde(default)]
    pub metadata: Option<Metadata>,
    #[serde(default)]
    pub usage: Option<ResponseUsage>,
    #[serde(rename = "previous_response_id", default)]
    pub previousResponseId: Option<String>,
    #[serde(rename = "parallel_tool_calls", default)]
    pub parallelToolCalls: Option<bool>,
    #[serde(default)]
    pub tools: Option<Vec<Value>>,
    #[serde(rename = "tool_choice", default)]
    pub toolChoice: Option<Value>,
    #[serde(default)]
    pub temperature: Option<f64>,
    #[serde(rename = "top_p", default)]
    pub topP: Option<f64>,
    #[serde(rename = "max_output_tokens", default)]
    pub maxOutputTokens: Option<u64>,
    #[serde(default)]
    pub reasoning: Option<ReasoningOptions>,
    #[serde(default)]
    pub text: Option<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for Response {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

impl Response {
    pub fn OutputText(&self) -> String {
        let mut text = String::new();
        for item in &self.output {
            if item.kind != "message" {
                continue;
            }
            if let Some(ResponseItemContent::Parts(parts)) = &item.content {
                for part in parts {
                    if part.kind == "output_text"
                        && let Some(value) = &part.text
                    {
                        text.push_str(value);
                    }
                }
            }
        }
        text
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ResponseRetrieveQuery {
    pub include: Vec<String>,
    pub includeObfuscation: Option<bool>,
    pub startingAfter: Option<u64>,
}

impl ResponseRetrieveQuery {
    fn Pairs(&self, streaming: bool) -> Vec<(String, String)> {
        let mut pairs: Vec<_> = self
            .include
            .iter()
            .map(|value| ("include".into(), value.clone()))
            .collect();
        if let Some(value) = self.includeObfuscation {
            pairs.push(("include_obfuscation".into(), value.to_string()));
        }
        if let Some(value) = self.startingAfter {
            pairs.push(("starting_after".into(), value.to_string()));
        }
        if streaming {
            pairs.push(("stream".into(), "true".into()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ResponseInputItemsQuery {
    pub page: CursorQuery,
    pub include: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ResponseCompactRequest {
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<ResponseInput>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        rename = "previous_response_id",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub previousResponseId: Optional<String>,
    #[serde(
        rename = "prompt_cache_key",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub promptCacheKey: Optional<String>,
    #[serde(
        rename = "prompt_cache_options",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub promptCacheOptions: Optional<Value>,
    #[serde(
        rename = "prompt_cache_retention",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub promptCacheRetention: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<ReasoningOptions>,
    #[serde(
        rename = "safety_identifier",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        rename = "service_tier",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub serviceTier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<ResponseTool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompactedResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: String,
    pub output: Vec<ResponseItem>,
    pub usage: ResponseUsage,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct InputTokenCountRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<ResponseInput>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        rename = "parallel_tool_calls",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub parallelToolCalls: Optional<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personality: Option<String>,
    #[serde(
        rename = "previous_response_id",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub previousResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<ReasoningOptions>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<ResponseTextConfig>,
    #[serde(
        rename = "tool_choice",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<ResponseTool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncation: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputTokenCountResponse {
    #[serde(rename = "input_tokens")]
    pub inputTokens: u64,
    pub object: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResponseStreamEvent {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "sequence_number", default)]
    pub sequenceNumber: Option<u64>,
    #[serde(default)]
    pub response: Option<Response>,
    #[serde(default)]
    pub item: Option<ResponseItem>,
    #[serde(default)]
    pub delta: Option<Value>,
    #[serde(rename = "item_id", default)]
    pub itemId: Option<String>,
    #[serde(rename = "output_index", default)]
    pub outputIndex: Option<u64>,
    #[serde(rename = "content_index", default)]
    pub contentIndex: Option<u64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl ResponseStreamEvent {
    pub fn TextDelta(&self) -> Option<&str> {
        (self.kind == "response.output_text.delta")
            .then(|| self.delta.as_ref().and_then(Value::as_str))
            .flatten()
    }
}

pub struct ResponsesResource<'a> {
    pub(crate) client: &'a Client,
}

impl Client {
    pub fn Responses(&self) -> ResponsesResource<'_> {
        ResponsesResource { client: self }
    }
}

impl ResponsesResource<'_> {
    pub async fn Create(&self, request: &ResponseCreateRequest) -> Result<Response, Error> {
        let body = request.Body(false)?;
        self.client
            .Request(Method::POST, "responses", &[], Some(&body))
            .await
    }

    pub async fn CreateStream(&self, request: &ResponseCreateRequest) -> Result<SseStream, Error> {
        let body = request.Body(true)?;
        self.client
            .Open(Method::POST, "responses", &[], Some(&body))
            .await
    }

    pub async fn Retrieve(
        &self,
        id: &str,
        query: &ResponseRetrieveQuery,
    ) -> Result<Response, Error> {
        let path = format!("responses/{}", EncodeSegment(id)?);
        let pairs = query.Pairs(false);
        self.client
            .Request(Method::GET, &path, &BorrowPairs(&pairs), None)
            .await
    }

    pub async fn RetrieveStream(
        &self,
        id: &str,
        query: &ResponseRetrieveQuery,
    ) -> Result<SseStream, Error> {
        let path = format!("responses/{}", EncodeSegment(id)?);
        let pairs = query.Pairs(true);
        self.client
            .Open(Method::GET, &path, &BorrowPairs(&pairs), None)
            .await
    }

    pub async fn Delete(&self, id: &str) -> Result<(), Error> {
        let path = format!("responses/{}", EncodeSegment(id)?);
        self.client.Request(Method::DELETE, &path, &[], None).await
    }

    pub async fn Cancel(&self, id: &str) -> Result<Response, Error> {
        let path = format!("responses/{}/cancel", EncodeSegment(id)?);
        self.client.Request(Method::POST, &path, &[], None).await
    }

    pub async fn Compact(
        &self,
        request: &ResponseCompactRequest,
    ) -> Result<CompactedResponse, Error> {
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, "responses/compact", &[], Some(&body))
            .await
    }

    pub async fn CountInputTokens(
        &self,
        request: &InputTokenCountRequest,
    ) -> Result<InputTokenCountResponse, Error> {
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, "responses/input_tokens", &[], Some(&body))
            .await
    }

    pub async fn ListInputItems(
        &self,
        id: &str,
        query: &ResponseInputItemsQuery,
    ) -> Result<CursorPage<ResponseItem>, Error> {
        let path = format!("responses/{}/input_items", EncodeSegment(id)?);
        let mut pairs = query.page.Pairs();
        pairs.extend(
            query
                .include
                .iter()
                .map(|value| ("include".into(), value.clone())),
        );
        self.client
            .Request(Method::GET, &path, &BorrowPairs(&pairs), None)
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn EncodesCommonResponseAndExplicitNulls() -> Result<(), Error> {
        let request = ResponseCreateRequest {
            instructions: Optional::Null,
            maxOutputTokens: Optional::Value(32),
            tools: Some(vec![ResponseTool::Function("lookup", None, Some(true))]),
            ..ResponseCreateRequest::New("fixture", "Hello")
        };
        let body = request.Body(false)?;
        assert_eq!(
            body,
            json!({"model":"fixture","input":"Hello","instructions":null,"max_output_tokens":32,
            "tools":[{"type":"function","name":"lookup","parameters":null,"strict":true}]})
        );
        assert_eq!(request.Body(true)?["stream"], true);
        let invalid = ResponseCreateRequest {
            temperature: Optional::Value(f64::NAN),
            ..request
        };
        assert!(invalid.Body(false).is_err());
        Ok(())
    }

    #[test]
    fn OutputTextSkipsReasoningRefusalAndUnknownItems() -> Result<(), serde_json::Error> {
        let response: Response = serde_json::from_value(json!({
            "id":"resp","object":"response","created_at":1,"model":"fixture",
            "output":[
                {"type":"reasoning","id":"reason","summary":[]},
                {"type":"message","role":"assistant","id":"msg","content":[
                    {"type":"output_text","text":"A","annotations":[]},
                    {"type":"refusal","refusal":"No"},
                    {"type":"output_text","text":"B","annotations":[]}
                ]},
                {"type":"future","id":"unknown","extra":{"x":1}}
            ]
        }))?;
        assert_eq!(response.OutputText(), "AB");
        assert_eq!(response.output[2].additional["extra"], json!({"x":1}));
        Ok(())
    }
}
