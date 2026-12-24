use crate::Models::{BorrowPairs, CursorPage, CursorQuery, Identified, Metadata, Optional};
use crate::{Client, EncodeSegment, Error, SseStream};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatImageUrl {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatInputAudio {
    pub data: String,
    pub format: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ChatContentPart {
    #[serde(rename = "text")]
    Text { text: String },
    #[serde(rename = "image_url")]
    Image {
        #[serde(rename = "image_url")]
        imageUrl: ChatImageUrl,
    },
    #[serde(rename = "input_audio")]
    Audio {
        #[serde(rename = "input_audio")]
        inputAudio: ChatInputAudio,
    },
    #[serde(rename = "file")]
    File { file: Value },
    #[serde(rename = "refusal")]
    Refusal { refusal: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatContent {
    Text(String),
    Parts(Vec<ChatContentPart>),
}

impl From<&str> for ChatContent {
    fn from(text: &str) -> Self {
        Self::Text(text.into())
    }
}

impl From<String> for ChatContent {
    fn from(text: String) -> Self {
        Self::Text(text)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatFunctionCall {
    pub name: String,
    pub arguments: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<ChatFunctionCall>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl ChatToolCall {
    pub fn Function(
        id: impl Into<String>,
        name: impl Into<String>,
        arguments: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            kind: "function".into(),
            function: Some(ChatFunctionCall {
                name: name.into(),
                arguments: arguments.into(),
            }),
            additional: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "role", rename_all = "lowercase")]
pub enum ChatInputMessage {
    System {
        content: ChatContent,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Developer {
        content: ChatContent,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    User {
        content: ChatContent,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Assistant {
        #[serde(default, skip_serializing_if = "Optional::IsMissing")]
        content: Optional<ChatContent>,
        #[serde(default, skip_serializing_if = "Optional::IsMissing")]
        refusal: Optional<String>,
        #[serde(rename = "tool_calls", skip_serializing_if = "Option::is_none")]
        toolCalls: Option<Vec<ChatToolCall>>,
        #[serde(
            rename = "function_call",
            default,
            skip_serializing_if = "Optional::IsMissing"
        )]
        functionCall: Optional<ChatFunctionCall>,
        #[serde(default, skip_serializing_if = "Optional::IsMissing")]
        audio: Optional<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Tool {
        content: ChatContent,
        #[serde(rename = "tool_call_id")]
        toolCallId: String,
    },
    Function {
        name: String,
        content: Option<String>,
    },
}

impl ChatInputMessage {
    pub fn UserText(text: impl Into<ChatContent>) -> Self {
        Self::User {
            content: text.into(),
            name: None,
        }
    }

    pub fn SystemText(text: impl Into<ChatContent>) -> Self {
        Self::System {
            content: text.into(),
            name: None,
        }
    }

    pub fn ToolText(toolCallId: impl Into<String>, text: impl Into<ChatContent>) -> Self {
        Self::Tool {
            toolCallId: toolCallId.into(),
            content: text.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatFunctionDefinition {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum KnownChatTool {
    #[serde(rename = "function")]
    Function { function: ChatFunctionDefinition },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatTool {
    Known(KnownChatTool),
    Raw(Value),
}

impl ChatTool {
    pub fn Function(function: ChatFunctionDefinition) -> Self {
        Self::Known(KnownChatTool::Function { function })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatJsonSchema {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ChatResponseFormat {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "json_object")]
    JsonObject,
    #[serde(rename = "json_schema")]
    JsonSchema {
        #[serde(rename = "json_schema")]
        jsonSchema: ChatJsonSchema,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatStop {
    Text(String),
    Sequences(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ChatStreamOptions {
    #[serde(rename = "include_usage", skip_serializing_if = "Option::is_none")]
    pub includeUsage: Option<bool>,
    #[serde(
        rename = "include_obfuscation",
        skip_serializing_if = "Option::is_none"
    )]
    pub includeObfuscation: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ChatCompletionCreateRequest {
    pub model: String,
    pub messages: Vec<ChatInputMessage>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(
        rename = "frequency_penalty",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub frequencyPenalty: Optional<f64>,
    #[serde(rename = "function_call", skip_serializing_if = "Option::is_none")]
    pub functionCall: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub functions: Option<Vec<ChatFunctionDefinition>>,
    #[serde(
        rename = "logit_bias",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub logitBias: Optional<BTreeMap<String, i32>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<bool>,
    #[serde(
        rename = "max_completion_tokens",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub maxCompletionTokens: Optional<u64>,
    #[serde(
        rename = "max_tokens",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub maxTokens: Optional<u64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Metadata>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub modalities: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub n: Optional<u32>,
    #[serde(
        rename = "parallel_tool_calls",
        skip_serializing_if = "Option::is_none"
    )]
    pub parallelToolCalls: Option<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prediction: Optional<Value>,
    #[serde(
        rename = "presence_penalty",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub presencePenalty: Optional<f64>,
    #[serde(
        rename = "prompt_cache_key",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub promptCacheKey: Optional<String>,
    #[serde(
        rename = "prompt_cache_options",
        skip_serializing_if = "Option::is_none"
    )]
    pub promptCacheOptions: Option<Value>,
    #[serde(
        rename = "prompt_cache_retention",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub promptCacheRetention: Optional<String>,
    #[serde(
        rename = "reasoning_effort",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub reasoningEffort: Optional<String>,
    #[serde(rename = "response_format", skip_serializing_if = "Option::is_none")]
    pub responseFormat: Option<ChatResponseFormat>,
    #[serde(
        rename = "safety_identifier",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub seed: Optional<i64>,
    #[serde(
        rename = "service_tier",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub serviceTier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stop: Optional<ChatStop>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(
        rename = "stream_options",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub streamOptions: Optional<ChatStreamOptions>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(rename = "tool_choice", skip_serializing_if = "Option::is_none")]
    pub toolChoice: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ChatTool>>,
    #[serde(
        rename = "top_logprobs",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub topLogprobs: Optional<u32>,
    #[serde(rename = "top_p", default, skip_serializing_if = "Optional::IsMissing")]
    pub topP: Optional<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<String>,
    #[serde(rename = "web_search_options", skip_serializing_if = "Option::is_none")]
    pub webSearchOptions: Option<Value>,
}

impl ChatCompletionCreateRequest {
    pub fn New(model: impl Into<String>, messages: Vec<ChatInputMessage>) -> Self {
        Self {
            model: model.into(),
            messages,
            ..Self::default()
        }
    }

    pub(crate) fn Body(&self, streaming: bool) -> Result<Value, Error> {
        if self.model.trim().is_empty() {
            return Err(Error::InvalidRequest("Model must not be empty".into()));
        }
        // The pinned SDK sends an explicitly empty messages array; its
        // acceptability is a provider concern, not a missing-input check.
        for value in [
            &self.frequencyPenalty,
            &self.presencePenalty,
            &self.temperature,
            &self.topP,
        ] {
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
pub struct ChatCompletionMessage {
    pub role: String,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub refusal: Option<String>,
    #[serde(default)]
    pub annotations: Option<Vec<Value>>,
    #[serde(default)]
    pub audio: Option<Value>,
    #[serde(rename = "function_call", default)]
    pub functionCall: Option<ChatFunctionCall>,
    #[serde(rename = "tool_calls", default)]
    pub toolCalls: Option<Vec<ChatToolCall>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatChoice {
    pub index: u32,
    #[serde(rename = "finish_reason")]
    pub finishReason: String,
    pub message: ChatCompletionMessage,
    #[serde(default)]
    pub logprobs: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CompletionTokenDetails {
    #[serde(rename = "audio_tokens", default)]
    pub audioTokens: Option<u64>,
    #[serde(rename = "reasoning_tokens", default)]
    pub reasoningTokens: Option<u64>,
    #[serde(rename = "accepted_prediction_tokens", default)]
    pub acceptedPredictionTokens: Option<u64>,
    #[serde(rename = "rejected_prediction_tokens", default)]
    pub rejectedPredictionTokens: Option<u64>,
    #[serde(rename = "text_tokens", default)]
    pub textTokens: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PromptTokenDetails {
    #[serde(rename = "audio_tokens", default)]
    pub audioTokens: Option<u64>,
    #[serde(rename = "cache_write_tokens", default)]
    pub cacheWriteTokens: Option<u64>,
    #[serde(rename = "cached_tokens", default)]
    pub cachedTokens: Option<u64>,
    #[serde(rename = "image_tokens", default)]
    pub imageTokens: Option<u64>,
    #[serde(rename = "text_tokens", default)]
    pub textTokens: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompletionUsage {
    #[serde(rename = "completion_tokens")]
    pub completionTokens: u64,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: u64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: u64,
    #[serde(rename = "completion_tokens_details", default)]
    pub completionTokensDetails: Option<CompletionTokenDetails>,
    #[serde(rename = "prompt_tokens_details", default)]
    pub promptTokensDetails: Option<PromptTokenDetails>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCompletion {
    pub id: String,
    pub object: String,
    pub created: i64,
    pub model: String,
    pub choices: Vec<ChatChoice>,
    #[serde(default)]
    pub usage: Option<CompletionUsage>,
    #[serde(default)]
    pub metadata: Option<Metadata>,
    #[serde(rename = "service_tier", default)]
    pub serviceTier: Option<String>,
    #[serde(rename = "system_fingerprint", default)]
    pub systemFingerprint: Option<String>,
    #[serde(default)]
    pub moderation: Option<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for ChatCompletion {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatFunctionDelta {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub arguments: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatToolDelta {
    pub index: u32,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub function: Option<ChatFunctionDelta>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatDelta {
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub refusal: Option<String>,
    #[serde(default)]
    pub audio: Option<Value>,
    #[serde(rename = "function_call", default)]
    pub functionCall: Option<ChatFunctionDelta>,
    #[serde(rename = "tool_calls", default)]
    pub toolCalls: Option<Vec<ChatToolDelta>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatChunkChoice {
    pub index: u32,
    pub delta: ChatDelta,
    #[serde(rename = "finish_reason", default)]
    pub finishReason: Option<String>,
    #[serde(default)]
    pub logprobs: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatCompletionChunk {
    pub id: String,
    pub object: String,
    pub created: i64,
    pub model: String,
    pub choices: Vec<ChatChunkChoice>,
    #[serde(default)]
    pub usage: Option<CompletionUsage>,
    #[serde(rename = "service_tier", default)]
    pub serviceTier: Option<String>,
    #[serde(rename = "system_fingerprint", default)]
    pub systemFingerprint: Option<String>,
    #[serde(default)]
    pub moderation: Option<Value>,
    #[serde(default)]
    pub obfuscation: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoredChatMessage {
    pub id: String,
    #[serde(rename = "content_parts", default)]
    pub contentParts: Option<Vec<Value>>,
    #[serde(flatten)]
    pub message: ChatCompletionMessage,
}

impl Identified for StoredChatMessage {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatCompletionDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ChatListQuery {
    pub page: CursorQuery,
    pub model: Option<String>,
    pub metadata: Option<Metadata>,
}

impl ChatListQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = self.page.Pairs();
        if let Some(model) = &self.model {
            pairs.push(("model".into(), model.clone()));
        }
        if let Some(metadata) = &self.metadata {
            pairs.extend(
                metadata
                    .iter()
                    .map(|(key, value)| (format!("metadata[{key}]"), value.clone())),
            );
        }
        pairs
    }
}

pub struct ChatCompletionsResource<'a> {
    pub(crate) client: &'a Client,
}

impl Client {
    pub fn ChatCompletions(&self) -> ChatCompletionsResource<'_> {
        ChatCompletionsResource { client: self }
    }
}

impl ChatCompletionsResource<'_> {
    pub async fn Create(
        &self,
        request: &ChatCompletionCreateRequest,
    ) -> Result<ChatCompletion, Error> {
        let body = request.Body(false)?;
        self.client
            .Request(Method::POST, "chat/completions", &[], Some(&body))
            .await
    }

    pub async fn CreateStream(
        &self,
        request: &ChatCompletionCreateRequest,
    ) -> Result<SseStream, Error> {
        let body = request.Body(true)?;
        self.client
            .Open(Method::POST, "chat/completions", &[], Some(&body))
            .await
    }

    pub async fn Retrieve(&self, id: &str) -> Result<ChatCompletion, Error> {
        let path = format!("chat/completions/{}", EncodeSegment(id)?);
        self.client.Request(Method::GET, &path, &[], None).await
    }

    pub async fn Update(
        &self,
        id: &str,
        metadata: Option<&Metadata>,
    ) -> Result<ChatCompletion, Error> {
        let path = format!("chat/completions/{}", EncodeSegment(id)?);
        let body = json!({"metadata": metadata});
        self.client
            .Request(Method::POST, &path, &[], Some(&body))
            .await
    }

    pub async fn List(&self, query: &ChatListQuery) -> Result<CursorPage<ChatCompletion>, Error> {
        let pairs = query.Pairs();
        self.client
            .Request(Method::GET, "chat/completions", &BorrowPairs(&pairs), None)
            .await
    }

    pub async fn Delete(&self, id: &str) -> Result<ChatCompletionDeleted, Error> {
        let path = format!("chat/completions/{}", EncodeSegment(id)?);
        self.client.Request(Method::DELETE, &path, &[], None).await
    }

    pub async fn ListMessages(
        &self,
        id: &str,
        query: &CursorQuery,
    ) -> Result<CursorPage<StoredChatMessage>, Error> {
        let path = format!("chat/completions/{}/messages", EncodeSegment(id)?);
        let pairs = query.Pairs();
        self.client
            .Request(Method::GET, &path, &BorrowPairs(&pairs), None)
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;

    #[test]
    fn ChatInputSerializesExternalAliasesAndNull() -> Result<(), Error> {
        let request = ChatCompletionCreateRequest {
            maxCompletionTokens: Optional::Value(10),
            stop: Optional::Null,
            streamOptions: Optional::Value(ChatStreamOptions {
                includeUsage: Some(true),
                includeObfuscation: None,
            }),
            ..ChatCompletionCreateRequest::New("fixture", vec![ChatInputMessage::UserText("Hello")])
        };
        assert_eq!(
            request.Body(false)?,
            json!({
                "model":"fixture","messages":[{"role":"user","content":"Hello"}],
                "max_completion_tokens":10,"stop":null,"stream_options":{"include_usage":true}
            })
        );
        assert_eq!(request.Body(true)?["stream"], true);
        let invalid = ChatCompletionCreateRequest {
            temperature: Optional::Value(f64::INFINITY),
            ..request
        };
        assert!(invalid.Body(false).is_err());
        assert!(
            ChatCompletionCreateRequest::New("", Vec::new())
                .Body(false)
                .is_err()
        );
        Ok(())
    }

    #[test]
    fn ChatToolArgumentsAndUsageRemainTyped() -> Result<(), serde_json::Error> {
        let completion: ChatCompletion = serde_json::from_value(json!({
            "id":"c","object":"chat.completion","created":1,"model":"fixture",
            "choices":[{"index":0,"finish_reason":"tool_calls","message":{
                "role":"assistant","content":null,"tool_calls":[{"id":"tool","type":"function","function":{"name":"lookup","arguments":"{\"x\":1}"}}]
            }}],"usage":{"completion_tokens":5,"prompt_tokens":2,"total_tokens":7,"prompt_tokens_details":{"cached_tokens":1}}
        }))?;
        let function = completion.choices[0]
            .message
            .toolCalls
            .as_ref()
            .and_then(|tools| tools[0].function.as_ref());
        assert_eq!(
            function.map(|value| value.arguments.as_str()),
            Some("{\"x\":1}")
        );
        assert_eq!(
            completion
                .usage
                .and_then(|usage| usage.promptTokensDetails)
                .and_then(|details| details.cachedTokens),
            Some(1)
        );
        Ok(())
    }
}
