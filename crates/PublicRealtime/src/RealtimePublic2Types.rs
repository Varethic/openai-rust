// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemAssistantMessageObjectLiteral {
    #[serde(rename = "realtime.item")]
    RealtimeItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemAssistantMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemAssistantMessageStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "in_progress")]
    InProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemAssistantMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemFunctionCallObjectLiteral {
    #[serde(rename = "realtime.item")]
    RealtimeItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemFunctionCallOutputObjectLiteral {
    #[serde(rename = "realtime.item")]
    RealtimeItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemFunctionCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "in_progress")]
    InProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemFunctionCallStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "in_progress")]
    InProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemFunctionCallTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemSystemMessageObjectLiteral {
    #[serde(rename = "realtime.item")]
    RealtimeItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemSystemMessageRoleLiteral {
    #[serde(rename = "system")]
    System,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemSystemMessageStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "in_progress")]
    InProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemSystemMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemUserMessageObjectLiteral {
    #[serde(rename = "realtime.item")]
    RealtimeItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemUserMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemUserMessageStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "in_progress")]
    InProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeConversationItemUserMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeMcpToolCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseMaxOutputTokensArm1Literal {
    #[serde(rename = "inf")]
    Inf,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseObjectLiteral {
    #[serde(rename = "realtime.response")]
    RealtimeResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseOutputModalitiesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "in_progress")]
    InProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseStatusReasonLiteral {
    #[serde(rename = "turn_detected")]
    TurnDetected,
    #[serde(rename = "client_cancelled")]
    ClientCancelled,
    #[serde(rename = "max_output_tokens")]
    MaxOutputTokens,
    #[serde(rename = "content_filter")]
    ContentFilter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseStatusTypeLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestIncludeItemLiteral {
    #[serde(rename = "item.input_audio_transcription.logprobs")]
    ItemInputAudioTranscriptionLogprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestOutputModalitiesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestTypeLiteral {
    #[serde(rename = "realtime")]
    Realtime,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranscriptionSessionCreateRequestIncludeItemLiteral {
    #[serde(rename = "item.input_audio_transcription.logprobs")]
    ItemInputAudioTranscriptionLogprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranscriptionSessionCreateRequestTypeLiteral {
    #[serde(rename = "transcription")]
    Transcription,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseDoneEventTypeLiteral {
    #[serde(rename = "response.done")]
    ResponseDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseFunctionCallArgumentsDeltaEventTypeLiteral {
    #[serde(rename = "response.function_call_arguments.delta")]
    ResponseFunctionCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseFunctionCallArgumentsDoneEventTypeLiteral {
    #[serde(rename = "response.function_call_arguments.done")]
    ResponseFunctionCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseItemReferenceTypeLiteral {
    #[serde(rename = "item_reference")]
    ItemReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseMcpCallArgumentsDeltaTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.delta")]
    ResponseMcpCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseMcpCallArgumentsDoneTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.done")]
    ResponseMcpCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseMcpCallCompletedTypeLiteral {
    #[serde(rename = "response.mcp_call.completed")]
    ResponseMcpCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseMcpCallFailedTypeLiteral {
    #[serde(rename = "response.mcp_call.failed")]
    ResponseMcpCallFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseMcpCallInProgressTypeLiteral {
    #[serde(rename = "response.mcp_call.in_progress")]
    ResponseMcpCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseOutputItemAddedEventTypeLiteral {
    #[serde(rename = "response.output_item.added")]
    ResponseOutputItemAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseOutputItemDoneEventTypeLiteral {
    #[serde(rename = "response.output_item.done")]
    ResponseOutputItemDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseTextDeltaEventTypeLiteral {
    #[serde(rename = "response.output_text.delta")]
    ResponseOutputTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseTextDoneEventTypeLiteral {
    #[serde(rename = "response.output_text.done")]
    ResponseOutputTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeSessionCreatedEventTypeLiteral {
    #[serde(rename = "session.created")]
    SessionCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeSessionUpdateEventTypeLiteral {
    #[serde(rename = "session.update")]
    SessionUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeSessionUpdatedEventTypeLiteral {
    #[serde(rename = "session.updated")]
    SessionUpdated,
}

fn PreservesUnionInput(actual: &Value, expected: &Value) -> bool {
    if actual == expected {
        return true;
    }
    match (actual, expected) {
        (Value::Object(a), Value::Object(e)) => e
            .iter()
            .all(|(k, v)| a.get(k).is_some_and(|item| PreservesUnionInput(item, v))),
        (Value::Array(a), Value::Array(e)) => {
            a.len() == e.len() && a.iter().zip(e).all(|(a, e)| PreservesUnionInput(a, e))
        }
        (Value::Number(a), Value::Number(b)) => {
            let (integer, float) = if a.is_f64() && !b.is_f64() {
                (b, a)
            } else if b.is_f64() && !a.is_f64() {
                (a, b)
            } else {
                return false;
            };
            let exact = integer
                .as_i64()
                .map(i128::from)
                .or_else(|| integer.as_u64().map(i128::from));
            exact.is_some_and(|n| {
                n.unsigned_abs() <= 9_007_199_254_740_992 && float.as_f64() == Some(n as f64)
            })
        }
        _ => false,
    }
}
fn TryUnionInput<T: serde::de::DeserializeOwned + Serialize>(value: &Value) -> Option<T> {
    let typed = serde_json::from_value::<T>(value.clone()).ok()?;
    let wire = serde_json::to_value(&typed).ok()?;
    PreservesUnionInput(&wire, value).then_some(typed)
}
#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeRealtimeResponseMaxOutputTokensUnion {
    Alternative1(i64),
    Alternative2(GenRealtimeRealtimeResponseMaxOutputTokensArm1Literal),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeResponseMaxOutputTokensUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<GenRealtimeRealtimeResponseMaxOutputTokensArm1Literal>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeResponseOutputItemAddedEventItemUnion {
    Alternative1(Box<GenRealtimeRealtimeConversationItemSystemMessage>),
    Alternative2(Box<GenRealtimeRealtimeConversationItemUserMessage>),
    Alternative3(Box<GenRealtimeRealtimeConversationItemAssistantMessage>),
    Alternative4(Box<GenRealtimeRealtimeConversationItemFunctionCall>),
    Alternative5(Box<GenRealtimeRealtimeConversationItemFunctionCallOutput>),
    Alternative6(Box<GenRealtimeRealtimeMcpApprovalResponse>),
    Alternative7(Box<GenRealtimeRealtimeMcpListTools>),
    Alternative8(Box<GenRealtimeRealtimeMcpToolCall>),
    Alternative9(Box<GenRealtimeRealtimeMcpApprovalRequest>),
}

impl<'de> Deserialize<'de> for GenRealtimeResponseOutputItemAddedEventItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemSystemMessage>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemUserMessage>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemAssistantMessage>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemFunctionCall>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemFunctionCallOutput>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpApprovalResponse>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpListTools>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpToolCall>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpApprovalRequest>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeResponseOutputItemDoneEventItemUnion {
    Alternative1(Box<GenRealtimeRealtimeConversationItemSystemMessage>),
    Alternative2(Box<GenRealtimeRealtimeConversationItemUserMessage>),
    Alternative3(Box<GenRealtimeRealtimeConversationItemAssistantMessage>),
    Alternative4(Box<GenRealtimeRealtimeConversationItemFunctionCall>),
    Alternative5(Box<GenRealtimeRealtimeConversationItemFunctionCallOutput>),
    Alternative6(Box<GenRealtimeRealtimeMcpApprovalResponse>),
    Alternative7(Box<GenRealtimeRealtimeMcpListTools>),
    Alternative8(Box<GenRealtimeRealtimeMcpToolCall>),
    Alternative9(Box<GenRealtimeRealtimeMcpApprovalRequest>),
}

impl<'de> Deserialize<'de> for GenRealtimeResponseOutputItemDoneEventItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemSystemMessage>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemUserMessage>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemAssistantMessage>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemFunctionCall>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeConversationItemFunctionCallOutput>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpApprovalResponse>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpListTools>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpToolCall>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeMcpApprovalRequest>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeSessionCreatedEventSessionUnion {
    Alternative1(Box<GenRealtimeRealtimeSessionCreateRequest>),
    Alternative2(Box<GenRealtimeRealtimeTranscriptionSessionCreateRequest>),
}

impl<'de> Deserialize<'de> for GenRealtimeSessionCreatedEventSessionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeSessionCreateRequest>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranscriptionSessionCreateRequest>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeSessionUpdateEventSessionUnion {
    Alternative1(Box<GenRealtimeRealtimeSessionCreateRequest>),
    Alternative2(Box<GenRealtimeRealtimeTranscriptionSessionCreateRequest>),
}

impl<'de> Deserialize<'de> for GenRealtimeSessionUpdateEventSessionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeSessionCreateRequest>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranscriptionSessionCreateRequest>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeSessionUpdatedEventSessionUnion {
    Alternative1(Box<GenRealtimeRealtimeSessionCreateRequest>),
    Alternative2(Box<GenRealtimeRealtimeTranscriptionSessionCreateRequest>),
}

impl<'de> Deserialize<'de> for GenRealtimeSessionUpdatedEventSessionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeSessionCreateRequest>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranscriptionSessionCreateRequest>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeConversationItemAssistantMessage {
    pub content: Vec<Value>,
    pub role: GenRealtimeRealtimeConversationItemAssistantMessageRoleLiteral,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeConversationItemAssistantMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenRealtimeRealtimeConversationItemAssistantMessageObjectLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenRealtimeRealtimeConversationItemAssistantMessageStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeConversationItemFunctionCall {
    pub arguments: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeConversationItemFunctionCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenRealtimeRealtimeConversationItemFunctionCallObjectLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenRealtimeRealtimeConversationItemFunctionCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeConversationItemFunctionCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeConversationItemFunctionCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenRealtimeRealtimeConversationItemFunctionCallOutputObjectLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenRealtimeRealtimeConversationItemFunctionCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeConversationItemSystemMessage {
    pub content: Vec<Value>,
    pub role: GenRealtimeRealtimeConversationItemSystemMessageRoleLiteral,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeConversationItemSystemMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenRealtimeRealtimeConversationItemSystemMessageObjectLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenRealtimeRealtimeConversationItemSystemMessageStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeConversationItemUserMessage {
    pub content: Vec<Value>,
    pub role: GenRealtimeRealtimeConversationItemUserMessageRoleLiteral,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeConversationItemUserMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenRealtimeRealtimeConversationItemUserMessageObjectLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenRealtimeRealtimeConversationItemUserMessageStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeMcpApprovalRequestTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeMcpApprovalResponse {
    pub id: String,
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeMcpListTools {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeMcpToolCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeMcpToolCallTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "approval_request_id"
    )]
    pub approvalRequestId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenRealtimeRealtimeResponseAudio>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "conversation_id"
    )]
    pub conversationId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<GenRealtimeRealtimeResponseMaxOutputTokensUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenRealtimeRealtimeResponseObjectLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_modalities"
    )]
    pub outputModalities: Optional<Vec<GenRealtimeRealtimeResponseOutputModalitiesItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenRealtimeRealtimeResponseStatusLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "status_details"
    )]
    pub statusDetails: Optional<Box<GenRealtimeRealtimeResponseStatus>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenRealtimeRealtimeResponseUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseAudio {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenRealtimeRealtimeResponseAudioOutput>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseAudioOutput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub voice: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseStatus {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenRealtimeRealtimeResponseStatusError>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<GenRealtimeRealtimeResponseStatusReasonLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenRealtimeRealtimeResponseStatusTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseStatusError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseUsage {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_token_details"
    )]
    pub inputTokenDetails: Optional<Box<GenRealtimeRealtimeResponseUsageInputTokenDetails>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_tokens"
    )]
    pub inputTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_token_details"
    )]
    pub outputTokenDetails: Optional<Box<GenRealtimeRealtimeResponseUsageOutputTokenDetails>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_tokens"
    )]
    pub outputTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "total_tokens"
    )]
    pub totalTokens: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseUsageInputTokenDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_tokens"
    )]
    pub audioTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cached_tokens"
    )]
    pub cachedTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cached_tokens_details"
    )]
    pub cachedTokensDetails: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_tokens"
    )]
    pub imageTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "text_tokens"
    )]
    pub textTokens: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseUsageOutputTokenDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_tokens"
    )]
    pub audioTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "text_tokens"
    )]
    pub textTokens: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateRequest {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeSessionCreateRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include: Optional<Vec<GenRealtimeRealtimeSessionCreateRequestIncludeItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_modalities"
    )]
    pub outputModalities:
        Optional<Vec<GenRealtimeRealtimeSessionCreateRequestOutputModalitiesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tracing: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionCreateRequest {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranscriptionSessionCreateRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include:
        Optional<Vec<GenRealtimeRealtimeTranscriptionSessionCreateRequestIncludeItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseDoneEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub response: Box<GenRealtimeRealtimeResponse>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseFunctionCallArgumentsDeltaEvent {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseFunctionCallArgumentsDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseFunctionCallArgumentsDoneEvent {
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub name: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseFunctionCallArgumentsDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseItemReference {
    pub id: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseItemReferenceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseMcpCallArgumentsDelta {
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseMcpCallArgumentsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseMcpCallArgumentsDone {
    pub arguments: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseMcpCallArgumentsDoneTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseMcpCallCompleted {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseMcpCallCompletedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseMcpCallFailed {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseMcpCallFailedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseMcpCallInProgress {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseMcpCallInProgressTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseOutputItemAddedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: GenRealtimeResponseOutputItemAddedEventItemUnion,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseOutputItemAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseOutputItemDoneEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: GenRealtimeResponseOutputItemDoneEventItemUnion,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseOutputItemDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseTextDeltaEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseTextDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseTextDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "response_id")]
    pub responseId: String,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseTextDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeSessionCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: GenRealtimeSessionCreatedEventSessionUnion,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeSessionCreatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeSessionUpdateEvent {
    pub session: GenRealtimeSessionUpdateEventSessionUnion,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeSessionUpdateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeSessionUpdatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: GenRealtimeSessionUpdatedEventSessionUnion,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeSessionUpdatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl std::fmt::Debug for GenRealtimeRealtimeConversationItemAssistantMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemAssistantMessage { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemAssistantMessageObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemAssistantMessageObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemAssistantMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemAssistantMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemAssistantMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemAssistantMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemAssistantMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemAssistantMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCall { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCallObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCallObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCallOutputObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCallOutputObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemFunctionCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemFunctionCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemSystemMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemSystemMessage { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemSystemMessageObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemSystemMessageObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemSystemMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemSystemMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemSystemMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemSystemMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemSystemMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemSystemMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemUserMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemUserMessage { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemUserMessageObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemUserMessageObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemUserMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemUserMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemUserMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemUserMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeConversationItemUserMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeConversationItemUserMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpToolCall { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponse { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseAudio { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseAudioOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseAudioOutput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseMaxOutputTokensArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseMaxOutputTokensArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseMaxOutputTokensUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseMaxOutputTokensUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseOutputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseOutputModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseStatus {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseStatus { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseStatusError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseStatusError { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseStatusReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseStatusReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseStatusTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseStatusTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseUsage { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseUsageInputTokenDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseUsageInputTokenDetails { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseUsageOutputTokenDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseUsageOutputTokenDetails { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestIncludeItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestOutputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestOutputModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateRequestIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeTranscriptionSessionCreateRequestIncludeItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionCreateRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseFunctionCallArgumentsDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseFunctionCallArgumentsDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseFunctionCallArgumentsDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseFunctionCallArgumentsDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseFunctionCallArgumentsDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseFunctionCallArgumentsDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseFunctionCallArgumentsDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseFunctionCallArgumentsDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseItemReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseItemReference { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseItemReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseItemReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallArgumentsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallArgumentsDelta { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallArgumentsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallArgumentsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallArgumentsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallArgumentsDone { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallArgumentsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallArgumentsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallCompleted { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallCompletedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallFailed { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallInProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallInProgress { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseMcpCallInProgressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseMcpCallInProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseOutputItemAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseOutputItemAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseOutputItemAddedEventItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseOutputItemAddedEventItemUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseOutputItemAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseOutputItemAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseOutputItemDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseOutputItemDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseOutputItemDoneEventItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseOutputItemDoneEventItemUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseOutputItemDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseOutputItemDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionCreatedEventSessionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionCreatedEventSessionUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionUpdateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionUpdateEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionUpdateEventSessionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionUpdateEventSessionUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionUpdateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionUpdateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionUpdatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionUpdatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionUpdatedEventSessionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionUpdatedEventSessionUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeSessionUpdatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionUpdatedEventTypeLiteral { .. }")
    }
}
