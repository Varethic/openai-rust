// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use crate::Omittable;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeAudioTranscriptionDelayLiteral {
    #[serde(rename = "minimal")]
    Minimal,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationCreatedEventConversationObjectLiteral {
    #[serde(rename = "realtime.conversation")]
    RealtimeConversation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationCreatedEventTypeLiteral {
    #[serde(rename = "conversation.created")]
    ConversationCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemAddedTypeLiteral {
    #[serde(rename = "conversation.item.added")]
    ConversationItemAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemCreateEventTypeLiteral {
    #[serde(rename = "conversation.item.create")]
    ConversationItemCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemCreatedEventTypeLiteral {
    #[serde(rename = "conversation.item.created")]
    ConversationItemCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemDeleteEventTypeLiteral {
    #[serde(rename = "conversation.item.delete")]
    ConversationItemDelete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemDeletedEventTypeLiteral {
    #[serde(rename = "conversation.item.deleted")]
    ConversationItemDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemDoneTypeLiteral {
    #[serde(rename = "conversation.item.done")]
    ConversationItemDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemInputAudioTranscriptionCompletedEventTypeLiteral {
    #[serde(rename = "conversation.item.input_audio_transcription.completed")]
    ConversationItemInputAudioTranscriptionCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDurationTypeLiteral
{
    #[serde(rename = "duration")]
    Duration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokensTypeLiteral
{
    #[serde(rename = "tokens")]
    Tokens,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemInputAudioTranscriptionDeltaEventTypeLiteral {
    #[serde(rename = "conversation.item.input_audio_transcription.delta")]
    ConversationItemInputAudioTranscriptionDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemInputAudioTranscriptionFailedEventTypeLiteral {
    #[serde(rename = "conversation.item.input_audio_transcription.failed")]
    ConversationItemInputAudioTranscriptionFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemInputAudioTranscriptionSegmentTypeLiteral {
    #[serde(rename = "conversation.item.input_audio_transcription.segment")]
    ConversationItemInputAudioTranscriptionSegment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemRetrieveEventTypeLiteral {
    #[serde(rename = "conversation.item.retrieve")]
    ConversationItemRetrieve,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemTruncateEventTypeLiteral {
    #[serde(rename = "conversation.item.truncate")]
    ConversationItemTruncate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeConversationItemTruncatedEventTypeLiteral {
    #[serde(rename = "conversation.item.truncated")]
    ConversationItemTruncated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferAppendEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.append")]
    InputAudioBufferAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferClearEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.clear")]
    InputAudioBufferClear,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferClearedEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.cleared")]
    InputAudioBufferCleared,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferCommitEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.commit")]
    InputAudioBufferCommit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferCommittedEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.committed")]
    InputAudioBufferCommitted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferDtmfEventReceivedEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.dtmf_event_received")]
    InputAudioBufferDtmfEventReceived,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferSpeechStartedEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.speech_started")]
    InputAudioBufferSpeechStarted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferSpeechStoppedEventTypeLiteral {
    #[serde(rename = "input_audio_buffer.speech_stopped")]
    InputAudioBufferSpeechStopped,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeInputAudioBufferTimeoutTriggeredTypeLiteral {
    #[serde(rename = "input_audio_buffer.timeout_triggered")]
    InputAudioBufferTimeoutTriggered,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeMcpListToolsCompletedTypeLiteral {
    #[serde(rename = "mcp_list_tools.completed")]
    McpListToolsCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeMcpListToolsFailedTypeLiteral {
    #[serde(rename = "mcp_list_tools.failed")]
    McpListToolsFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeMcpListToolsInProgressTypeLiteral {
    #[serde(rename = "mcp_list_tools.in_progress")]
    McpListToolsInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeOutputAudioBufferClearEventTypeLiteral {
    #[serde(rename = "output_audio_buffer.clear")]
    OutputAudioBufferClear,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRateLimitsUpdatedEventRateLimitNameLiteral {
    #[serde(rename = "requests")]
    Requests,
    #[serde(rename = "tokens")]
    Tokens,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRateLimitsUpdatedEventTypeLiteral {
    #[serde(rename = "rate_limits.updated")]
    RateLimitsUpdated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeAudioConfigOutputVoiceArm1Literal {
    #[serde(rename = "alloy")]
    Alloy,
    #[serde(rename = "ash")]
    Ash,
    #[serde(rename = "ballad")]
    Ballad,
    #[serde(rename = "coral")]
    Coral,
    #[serde(rename = "echo")]
    Echo,
    #[serde(rename = "sage")]
    Sage,
    #[serde(rename = "shimmer")]
    Shimmer,
    #[serde(rename = "verse")]
    Verse,
    #[serde(rename = "marin")]
    Marin,
    #[serde(rename = "cedar")]
    Cedar,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeAudioFormatsAudioPCMATypeLiteral {
    #[serde(rename = "audio/pcma")]
    AudioPcma,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeAudioFormatsAudioPCMTypeLiteral {
    #[serde(rename = "audio/pcm")]
    AudioPcm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeAudioFormatsAudioPCMUTypeLiteral {
    #[serde(rename = "audio/pcmu")]
    AudioPcmu,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadEagernessLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadTypeLiteral {
    #[serde(rename = "semantic_vad")]
    SemanticVad,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeAudioInputTurnDetectionServerVadTypeLiteral {
    #[serde(rename = "server_vad")]
    ServerVad,
}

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
pub enum GenRealtimeRealtimeErrorEventTypeLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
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
pub enum GenRealtimeRealtimeMcpProtocolErrorTypeLiteral {
    #[serde(rename = "protocol_error")]
    ProtocolError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeMcpToolCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeMcpToolExecutionErrorTypeLiteral {
    #[serde(rename = "tool_execution_error")]
    ToolExecutionError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeMcphttpErrorTypeLiteral {
    #[serde(rename = "http_error")]
    HttpError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeReasoningEffortLiteral {
    #[serde(rename = "minimal")]
    Minimal,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseCreateAudioOutputOutputVoiceArm1Literal {
    #[serde(rename = "alloy")]
    Alloy,
    #[serde(rename = "ash")]
    Ash,
    #[serde(rename = "ballad")]
    Ballad,
    #[serde(rename = "coral")]
    Coral,
    #[serde(rename = "echo")]
    Echo,
    #[serde(rename = "sage")]
    Sage,
    #[serde(rename = "shimmer")]
    Shimmer,
    #[serde(rename = "verse")]
    Verse,
    #[serde(rename = "marin")]
    Marin,
    #[serde(rename = "cedar")]
    Cedar,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseCreateMcpToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseCreateMcpToolConnectorIdLiteral {
    #[serde(rename = "connector_dropbox")]
    ConnectorDropbox,
    #[serde(rename = "connector_gmail")]
    ConnectorGmail,
    #[serde(rename = "connector_googlecalendar")]
    ConnectorGooglecalendar,
    #[serde(rename = "connector_googledrive")]
    ConnectorGoogledrive,
    #[serde(rename = "connector_microsoftteams")]
    ConnectorMicrosoftteams,
    #[serde(rename = "connector_outlookcalendar")]
    ConnectorOutlookcalendar,
    #[serde(rename = "connector_outlookemail")]
    ConnectorOutlookemail,
    #[serde(rename = "connector_sharepoint")]
    ConnectorSharepoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueArm1Literal {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "never")]
    Never,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseCreateMcpToolTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeResponseCreateParamsOutputModalitiesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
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
pub enum GenRealtimeRealtimeServerEventConversationItemRetrievedTypeLiteral {
    #[serde(rename = "conversation.item.retrieved")]
    ConversationItemRetrieved,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeServerEventOutputAudioBufferClearedTypeLiteral {
    #[serde(rename = "output_audio_buffer.cleared")]
    OutputAudioBufferCleared,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeServerEventOutputAudioBufferStartedTypeLiteral {
    #[serde(rename = "output_audio_buffer.started")]
    OutputAudioBufferStarted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeServerEventOutputAudioBufferStoppedTypeLiteral {
    #[serde(rename = "output_audio_buffer.stopped")]
    OutputAudioBufferStopped,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestIncludeItemLiteral {
    #[serde(rename = "item.input_audio_transcription.logprobs")]
    ItemInputAudioTranscriptionLogprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensArm1Literal {
    #[serde(rename = "inf")]
    Inf,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestOutputModalitiesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestTracingValueArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestTruncationArm0Literal {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateRequestTypeLiteral {
    #[serde(rename = "realtime")]
    Realtime,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateResponseIncludeItemLiteral {
    #[serde(rename = "item.input_audio_transcription.logprobs")]
    ItemInputAudioTranscriptionLogprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensArm1Literal {
    #[serde(rename = "inf")]
    Inf,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateResponseObjectLiteral {
    #[serde(rename = "realtime.session")]
    RealtimeSession,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateResponseOutputModalitiesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateResponseTracingValueArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateResponseTruncationArm0Literal {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeSessionCreateResponseTypeLiteral {
    #[serde(rename = "realtime")]
    Realtime,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeToolsConfigUnionMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeToolsConfigUnionMcpConnectorIdLiteral {
    #[serde(rename = "connector_dropbox")]
    ConnectorDropbox,
    #[serde(rename = "connector_gmail")]
    ConnectorGmail,
    #[serde(rename = "connector_googlecalendar")]
    ConnectorGooglecalendar,
    #[serde(rename = "connector_googledrive")]
    ConnectorGoogledrive,
    #[serde(rename = "connector_microsoftteams")]
    ConnectorMicrosoftteams,
    #[serde(rename = "connector_outlookcalendar")]
    ConnectorOutlookcalendar,
    #[serde(rename = "connector_outlookemail")]
    ConnectorOutlookemail,
    #[serde(rename = "connector_sharepoint")]
    ConnectorSharepoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeToolsConfigUnionMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadEagernessLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadTypeLiteral {
    #[serde(rename = "semantic_vad")]
    SemanticVad,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVadTypeLiteral {
    #[serde(rename = "server_vad")]
    ServerVad,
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
pub enum GenRealtimeRealtimeTranscriptionSessionCreateResponseIncludeItemLiteral {
    #[serde(rename = "item.input_audio_transcription.logprobs")]
    ItemInputAudioTranscriptionLogprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranscriptionSessionCreateResponseTypeLiteral {
    #[serde(rename = "transcription")]
    Transcription,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParamTypeLiteral {
    #[serde(rename = "session.input_audio_buffer.append")]
    SessionInputAudioBufferAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationInputAudioBufferAppendEventTypeLiteral {
    #[serde(rename = "session.input_audio_buffer.append")]
    SessionInputAudioBufferAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationInputTranscriptDeltaEventTypeLiteral {
    #[serde(rename = "session.input_transcript.delta")]
    SessionInputTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationOutputAudioDeltaEventFormatLiteral {
    #[serde(rename = "pcm16")]
    Pcm16,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationOutputAudioDeltaEventTypeLiteral {
    #[serde(rename = "session.output_audio.delta")]
    SessionOutputAudioDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationOutputTranscriptDeltaEventTypeLiteral {
    #[serde(rename = "session.output_transcript.delta")]
    SessionOutputTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionCloseEventParamTypeLiteral {
    #[serde(rename = "session.close")]
    SessionClose,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionCloseEventTypeLiteral {
    #[serde(rename = "session.close")]
    SessionClose,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionClosedEventTypeLiteral {
    #[serde(rename = "session.closed")]
    SessionClosed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionCreatedEventTypeLiteral {
    #[serde(rename = "session.created")]
    SessionCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionTypeLiteral {
    #[serde(rename = "translation")]
    Translation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionUpdateEventParamTypeLiteral {
    #[serde(rename = "session.update")]
    SessionUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionUpdateEventTypeLiteral {
    #[serde(rename = "session.update")]
    SessionUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionUpdatedEventTypeLiteral {
    #[serde(rename = "session.updated")]
    SessionUpdated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTruncationRetentionRatioTypeLiteral {
    #[serde(rename = "retention_ratio")]
    RetentionRatio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseAudioDeltaEventTypeLiteral {
    #[serde(rename = "response.output_audio.delta")]
    ResponseOutputAudioDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseAudioDoneEventTypeLiteral {
    #[serde(rename = "response.output_audio.done")]
    ResponseOutputAudioDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseAudioTranscriptDeltaEventTypeLiteral {
    #[serde(rename = "response.output_audio_transcript.delta")]
    ResponseOutputAudioTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseAudioTranscriptDoneEventTypeLiteral {
    #[serde(rename = "response.output_audio_transcript.done")]
    ResponseOutputAudioTranscriptDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseCancelEventTypeLiteral {
    #[serde(rename = "response.cancel")]
    ResponseCancel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseContentPartAddedEventPartTypeLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseContentPartAddedEventTypeLiteral {
    #[serde(rename = "response.content_part.added")]
    ResponseContentPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseContentPartDoneEventPartTypeLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseContentPartDoneEventTypeLiteral {
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseCreateEventTypeLiteral {
    #[serde(rename = "response.create")]
    ResponseCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeResponseCreatedEventTypeLiteral {
    #[serde(rename = "response.created")]
    ResponseCreated,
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicRealtimeNoiseReductionTypeLiteral {
    #[serde(rename = "near_field")]
    NearField,
    #[serde(rename = "far_field")]
    FarField,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicRealtimeRealtimeReasoningEffortLiteral {
    #[serde(rename = "minimal")]
    Minimal,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicRealtimeRealtimeToolChoiceConfigArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicRealtimeRealtimeTracingConfigValueArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicRealtimeRealtimeTruncationArm0Literal {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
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
pub enum GenRealtimeConversationItemAddedItemUnion {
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

impl<'de> Deserialize<'de> for GenRealtimeConversationItemAddedItemUnion {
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
pub enum GenRealtimeConversationItemCreateEventItemUnion {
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

impl<'de> Deserialize<'de> for GenRealtimeConversationItemCreateEventItemUnion {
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
pub enum GenRealtimeConversationItemCreatedEventItemUnion {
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

impl<'de> Deserialize<'de> for GenRealtimeConversationItemCreatedEventItemUnion {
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
pub enum GenRealtimeConversationItemDoneItemUnion {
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

impl<'de> Deserialize<'de> for GenRealtimeConversationItemDoneItemUnion {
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
pub enum GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageUnion {
    Alternative1(Box<GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokens>),
Alternative2(Box<GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDuration>),
}

impl<'de> Deserialize<'de>
    for GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageUnion
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v)=TryUnionInput::<Box<GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokens>>(&value){return Ok(Self::Alternative1(v));}
        if let Some(v)=TryUnionInput::<Box<GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDuration>>(&value){return Ok(Self::Alternative2(v));}
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsValueUnion {
    Alternative1(Vec<String>),
    Alternative2(Box<GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsMcpToolFilter>),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Vec<String>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsMcpToolFilter>,
        >(&value)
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
pub enum GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueUnion {
    Alternative1(Box<GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalMcpToolApprovalFilter>),
    Alternative2(GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueArm1Literal),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalMcpToolApprovalFilter>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueArm1Literal,
        >(&value)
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
pub enum GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensUnion {
    Alternative1(i64),
    Alternative2(GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensArm1Literal),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensArm1Literal,
        >(&value)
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
pub enum GenRealtimeRealtimeSessionCreateRequestTracingValueUnion {
    Alternative1(GenRealtimeRealtimeSessionCreateRequestTracingValueArm0Literal),
    Alternative2(Box<GenRealtimeRealtimeTracingConfigTracingConfiguration>),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeSessionCreateRequestTracingValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenRealtimeRealtimeSessionCreateRequestTracingValueArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTracingConfigTracingConfiguration>>(&value)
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
pub enum GenRealtimeRealtimeSessionCreateRequestTruncationUnion {
    Alternative1(GenRealtimeRealtimeSessionCreateRequestTruncationArm0Literal),
    Alternative2(Box<GenRealtimeRealtimeTruncationRetentionRatio>),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeSessionCreateRequestTruncationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenRealtimeRealtimeSessionCreateRequestTruncationArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeTruncationRetentionRatio>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensUnion {
    Alternative1(i64),
    Alternative2(GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensArm1Literal),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensArm1Literal,
        >(&value)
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
pub enum GenRealtimeRealtimeSessionCreateResponseTracingValueUnion {
    Alternative1(GenRealtimeRealtimeSessionCreateResponseTracingValueArm0Literal),
    Alternative2(Box<GenRealtimeRealtimeSessionCreateResponseTracingTracingConfiguration>),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeSessionCreateResponseTracingValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenRealtimeRealtimeSessionCreateResponseTracingValueArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeRealtimeSessionCreateResponseTracingTracingConfiguration>,
        >(&value)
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
pub enum GenRealtimeRealtimeSessionCreateResponseTruncationUnion {
    Alternative1(GenRealtimeRealtimeSessionCreateResponseTruncationArm0Literal),
    Alternative2(Box<GenRealtimeRealtimeTruncationRetentionRatio>),
}

impl<'de> Deserialize<'de> for GenRealtimeRealtimeSessionCreateResponseTruncationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenRealtimeRealtimeSessionCreateResponseTruncationArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeTruncationRetentionRatio>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeConnectClientEventParamUnion {
    Alternative1(Box<GenRealtimeRealtimeTranslationSessionUpdateEventParam>),
    Alternative2(Box<GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParam>),
    Alternative3(Box<GenRealtimeRealtimeTranslationSessionCloseEventParam>),
}

impl<'de> Deserialize<'de> for PublicRealtimeConnectClientEventParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationSessionUpdateEventParam>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParam>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationSessionCloseEventParam>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeConversationItemUnion {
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

impl<'de> Deserialize<'de> for PublicRealtimeConversationItemUnion {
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
pub enum PublicRealtimeRealtimeAudioFormatsUnion {
    Alternative1(Box<GenRealtimeRealtimeAudioFormatsAudioPCM>),
    Alternative2(Box<GenRealtimeRealtimeAudioFormatsAudioPCMU>),
    Alternative3(Box<GenRealtimeRealtimeAudioFormatsAudioPCMA>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeAudioFormatsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeAudioFormatsAudioPCM>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeAudioFormatsAudioPCMU>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeAudioFormatsAudioPCMA>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeRealtimeAudioInputTurnDetectionValueUnion {
    Alternative1(Box<GenRealtimeRealtimeAudioInputTurnDetectionServerVad>),
    Alternative2(Box<GenRealtimeRealtimeAudioInputTurnDetectionSemanticVad>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeAudioInputTurnDetectionValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeAudioInputTurnDetectionServerVad>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeAudioInputTurnDetectionSemanticVad>>(&value)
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
pub enum PublicRealtimeRealtimeClientEventUnion {
    Alternative1(Box<GenRealtimeConversationItemCreateEvent>),
    Alternative2(Box<GenRealtimeConversationItemDeleteEvent>),
    Alternative3(Box<GenRealtimeConversationItemRetrieveEvent>),
    Alternative4(Box<GenRealtimeConversationItemTruncateEvent>),
    Alternative5(Box<GenRealtimeInputAudioBufferAppendEvent>),
    Alternative6(Box<GenRealtimeInputAudioBufferClearEvent>),
    Alternative7(Box<GenRealtimeOutputAudioBufferClearEvent>),
    Alternative8(Box<GenRealtimeInputAudioBufferCommitEvent>),
    Alternative9(Box<GenRealtimeResponseCancelEvent>),
    Alternative10(Box<GenRealtimeResponseCreateEvent>),
    Alternative11(Box<GenRealtimeSessionUpdateEvent>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeClientEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemCreateEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemDeleteEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemRetrieveEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemTruncateEvent>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferAppendEvent>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferClearEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeOutputAudioBufferClearEvent>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferCommitEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseCancelEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseCreateEvent>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeSessionUpdateEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeRealtimeServerEventUnion {
    Alternative1(Box<GenRealtimeConversationCreatedEvent>),
    Alternative2(Box<GenRealtimeConversationItemCreatedEvent>),
    Alternative3(Box<GenRealtimeConversationItemDeletedEvent>),
    Alternative4(Box<GenRealtimeConversationItemInputAudioTranscriptionCompletedEvent>),
    Alternative5(Box<GenRealtimeConversationItemInputAudioTranscriptionDeltaEvent>),
    Alternative6(Box<GenRealtimeConversationItemInputAudioTranscriptionFailedEvent>),
    Alternative7(Box<GenRealtimeRealtimeServerEventConversationItemRetrieved>),
    Alternative8(Box<GenRealtimeConversationItemTruncatedEvent>),
    Alternative9(Box<GenRealtimeRealtimeErrorEvent>),
    Alternative10(Box<GenRealtimeInputAudioBufferClearedEvent>),
    Alternative11(Box<GenRealtimeInputAudioBufferCommittedEvent>),
    Alternative12(Box<GenRealtimeInputAudioBufferDtmfEventReceivedEvent>),
    Alternative13(Box<GenRealtimeInputAudioBufferSpeechStartedEvent>),
    Alternative14(Box<GenRealtimeInputAudioBufferSpeechStoppedEvent>),
    Alternative15(Box<GenRealtimeRateLimitsUpdatedEvent>),
    Alternative16(Box<GenRealtimeResponseAudioDeltaEvent>),
    Alternative17(Box<GenRealtimeResponseAudioDoneEvent>),
    Alternative18(Box<GenRealtimeResponseAudioTranscriptDeltaEvent>),
    Alternative19(Box<GenRealtimeResponseAudioTranscriptDoneEvent>),
    Alternative20(Box<GenRealtimeResponseContentPartAddedEvent>),
    Alternative21(Box<GenRealtimeResponseContentPartDoneEvent>),
    Alternative22(Box<GenRealtimeResponseCreatedEvent>),
    Alternative23(Box<GenRealtimeResponseDoneEvent>),
    Alternative24(Box<GenRealtimeResponseFunctionCallArgumentsDeltaEvent>),
    Alternative25(Box<GenRealtimeResponseFunctionCallArgumentsDoneEvent>),
    Alternative26(Box<GenRealtimeResponseOutputItemAddedEvent>),
    Alternative27(Box<GenRealtimeResponseOutputItemDoneEvent>),
    Alternative28(Box<GenRealtimeResponseTextDeltaEvent>),
    Alternative29(Box<GenRealtimeResponseTextDoneEvent>),
    Alternative30(Box<GenRealtimeSessionCreatedEvent>),
    Alternative31(Box<GenRealtimeSessionUpdatedEvent>),
    Alternative32(Box<GenRealtimeRealtimeServerEventOutputAudioBufferStarted>),
    Alternative33(Box<GenRealtimeRealtimeServerEventOutputAudioBufferStopped>),
    Alternative34(Box<GenRealtimeRealtimeServerEventOutputAudioBufferCleared>),
    Alternative35(Box<GenRealtimeConversationItemAdded>),
    Alternative36(Box<GenRealtimeConversationItemDone>),
    Alternative37(Box<GenRealtimeInputAudioBufferTimeoutTriggered>),
    Alternative38(Box<GenRealtimeConversationItemInputAudioTranscriptionSegment>),
    Alternative39(Box<GenRealtimeMcpListToolsInProgress>),
    Alternative40(Box<GenRealtimeMcpListToolsCompleted>),
    Alternative41(Box<GenRealtimeMcpListToolsFailed>),
    Alternative42(Box<GenRealtimeResponseMcpCallArgumentsDelta>),
    Alternative43(Box<GenRealtimeResponseMcpCallArgumentsDone>),
    Alternative44(Box<GenRealtimeResponseMcpCallInProgress>),
    Alternative45(Box<GenRealtimeResponseMcpCallCompleted>),
    Alternative46(Box<GenRealtimeResponseMcpCallFailed>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeServerEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationCreatedEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemCreatedEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemDeletedEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeConversationItemInputAudioTranscriptionCompletedEvent>,
        >(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeConversationItemInputAudioTranscriptionDeltaEvent>,
        >(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeConversationItemInputAudioTranscriptionFailedEvent>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeServerEventConversationItemRetrieved>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemTruncatedEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeErrorEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferClearedEvent>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferCommittedEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeInputAudioBufferDtmfEventReceivedEvent>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferSpeechStartedEvent>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferSpeechStoppedEvent>>(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRateLimitsUpdatedEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseAudioDeltaEvent>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseAudioDoneEvent>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseAudioTranscriptDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseAudioTranscriptDoneEvent>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseContentPartAddedEvent>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseContentPartDoneEvent>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseCreatedEvent>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseDoneEvent>>(&value) {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeResponseFunctionCallArgumentsDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeResponseFunctionCallArgumentsDoneEvent>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseOutputItemAddedEvent>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseOutputItemDoneEvent>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseTextDeltaEvent>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseTextDoneEvent>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeSessionCreatedEvent>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeSessionUpdatedEvent>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeServerEventOutputAudioBufferStarted>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeServerEventOutputAudioBufferStopped>>(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeServerEventOutputAudioBufferCleared>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemAdded>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeConversationItemDone>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeInputAudioBufferTimeoutTriggered>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeConversationItemInputAudioTranscriptionSegment>>(&value)
        {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeMcpListToolsInProgress>>(&value) {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeMcpListToolsCompleted>>(&value) {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeMcpListToolsFailed>>(&value) {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseMcpCallArgumentsDelta>>(&value) {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseMcpCallArgumentsDone>>(&value) {
            return Ok(Self::Alternative43(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseMcpCallInProgress>>(&value) {
            return Ok(Self::Alternative44(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseMcpCallCompleted>>(&value) {
            return Ok(Self::Alternative45(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeResponseMcpCallFailed>>(&value) {
            return Ok(Self::Alternative46(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeRealtimeToolChoiceConfigUnion {
    Alternative1(PublicRealtimeRealtimeToolChoiceConfigArm0Literal),
    Alternative2(Box<GenResponsesToolChoiceFunction>),
    Alternative3(Box<GenResponsesToolChoiceMcp>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeToolChoiceConfigUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<PublicRealtimeRealtimeToolChoiceConfigArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolChoiceFunction>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolChoiceMcp>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeRealtimeToolsConfigUnionUnion {
    Alternative1(Box<GenRealtimeRealtimeFunctionTool>),
    Alternative2(Box<GenRealtimeRealtimeToolsConfigUnionMcp>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeToolsConfigUnionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeFunctionTool>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeToolsConfigUnionMcp>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeRealtimeTracingConfigValueUnion {
    Alternative1(PublicRealtimeRealtimeTracingConfigValueArm0Literal),
    Alternative2(Box<GenRealtimeRealtimeTracingConfigTracingConfiguration>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeTracingConfigValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<PublicRealtimeRealtimeTracingConfigValueArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTracingConfigTracingConfiguration>>(&value)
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
pub enum PublicRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionValueUnion {
    Alternative1(Box<GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVad>),
    Alternative2(Box<GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVad>),
}

impl<'de> Deserialize<'de>
    for PublicRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionValueUnion
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVad>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVad>,
        >(&value)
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
pub enum PublicRealtimeRealtimeTranslationClientEventUnion {
    Alternative1(Box<GenRealtimeRealtimeTranslationSessionUpdateEvent>),
    Alternative2(Box<GenRealtimeRealtimeTranslationInputAudioBufferAppendEvent>),
    Alternative3(Box<GenRealtimeRealtimeTranslationSessionCloseEvent>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeTranslationClientEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationSessionUpdateEvent>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationInputAudioBufferAppendEvent>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationSessionCloseEvent>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeRealtimeTranslationServerEventUnion {
    Alternative1(Box<GenRealtimeRealtimeErrorEvent>),
    Alternative2(Box<GenRealtimeRealtimeTranslationSessionCreatedEvent>),
    Alternative3(Box<GenRealtimeRealtimeTranslationSessionUpdatedEvent>),
    Alternative4(Box<GenRealtimeRealtimeTranslationSessionClosedEvent>),
    Alternative5(Box<GenRealtimeRealtimeTranslationInputTranscriptDeltaEvent>),
    Alternative6(Box<GenRealtimeRealtimeTranslationOutputTranscriptDeltaEvent>),
    Alternative7(Box<GenRealtimeRealtimeTranslationOutputAudioDeltaEvent>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeTranslationServerEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeErrorEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationSessionCreatedEvent>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationSessionUpdatedEvent>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationSessionClosedEvent>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationInputTranscriptDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationOutputTranscriptDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenRealtimeRealtimeTranslationOutputAudioDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicRealtimeRealtimeTruncationUnion {
    Alternative1(PublicRealtimeRealtimeTruncationArm0Literal),
    Alternative2(Box<GenRealtimeRealtimeTruncationRetentionRatio>),
}

impl<'de> Deserialize<'de> for PublicRealtimeRealtimeTruncationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<PublicRealtimeRealtimeTruncationArm0Literal>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenRealtimeRealtimeTruncationRetentionRatio>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionLanguage {
    pub code: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeAudioTranscription {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delay: Optional<GenRealtimeAudioTranscriptionDelayLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keywords: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub language: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub languages: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationCreatedEvent {
    pub conversation: Box<GenRealtimeConversationCreatedEventConversation>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationCreatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationCreatedEventConversation {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenRealtimeConversationCreatedEventConversationObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemAdded {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: GenRealtimeConversationItemAddedItemUnion,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemAddedTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_item_id"
    )]
    pub previousItemId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemCreateEvent {
    pub item: GenRealtimeConversationItemCreateEventItemUnion,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemCreateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_item_id"
    )]
    pub previousItemId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: GenRealtimeConversationItemCreatedEventItemUnion,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemCreatedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_item_id"
    )]
    pub previousItemId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemDeleteEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemDeleteEventTypeLiteral,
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
pub struct GenRealtimeConversationItemDeletedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemDeletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemDone {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: GenRealtimeConversationItemDoneItemUnion,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemDoneTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_item_id"
    )]
    pub previousItemId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemInputAudioTranscriptionCompletedEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub transcript: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemInputAudioTranscriptionCompletedEventTypeLiteral,
    pub usage: GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageUnion,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub languages: Optional<Vec<Box<GenAudioTranscriptionLanguage>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Vec<Box<GenRealtimeLogProbProperties>>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDuration {
    pub seconds: f64,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDurationTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokens {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokensTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "input_token_details")]
    pub inputTokenDetails: Optional<Value>,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemInputAudioTranscriptionDeltaEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemInputAudioTranscriptionDeltaEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "content_index"
    )]
    pub contentIndex: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delta: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Vec<Box<GenRealtimeLogProbProperties>>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemInputAudioTranscriptionFailedEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub error: Box<GenRealtimeConversationItemInputAudioTranscriptionFailedEventError>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemInputAudioTranscriptionFailedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemInputAudioTranscriptionFailedEventError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemInputAudioTranscriptionSegment {
    pub id: String,
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub end: f64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub speaker: String,
    pub start: f64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemInputAudioTranscriptionSegmentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeConversationItemRetrieveEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemRetrieveEventTypeLiteral,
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
pub struct GenRealtimeConversationItemTruncateEvent {
    #[serde(rename = "audio_end_ms")]
    pub audioEndMs: i64,
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemTruncateEventTypeLiteral,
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
pub struct GenRealtimeConversationItemTruncatedEvent {
    #[serde(rename = "audio_end_ms")]
    pub audioEndMs: i64,
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeConversationItemTruncatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeInputAudioBufferAppendEvent {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferAppendEventTypeLiteral,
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
pub struct GenRealtimeInputAudioBufferClearEvent {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferClearEventTypeLiteral,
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
pub struct GenRealtimeInputAudioBufferClearedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferClearedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeInputAudioBufferCommitEvent {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferCommitEventTypeLiteral,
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
pub struct GenRealtimeInputAudioBufferCommittedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferCommittedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_item_id"
    )]
    pub previousItemId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeInputAudioBufferDtmfEventReceivedEvent {
    pub event: String,
    #[serde(rename = "received_at")]
    pub receivedAt: i64,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferDtmfEventReceivedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeInputAudioBufferSpeechStartedEvent {
    #[serde(rename = "audio_start_ms")]
    pub audioStartMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferSpeechStartedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeInputAudioBufferSpeechStoppedEvent {
    #[serde(rename = "audio_end_ms")]
    pub audioEndMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferSpeechStoppedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeInputAudioBufferTimeoutTriggered {
    #[serde(rename = "audio_end_ms")]
    pub audioEndMs: i64,
    #[serde(rename = "audio_start_ms")]
    pub audioStartMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeInputAudioBufferTimeoutTriggeredTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeLogProbProperties {
    pub token: String,
    pub bytes: Vec<i64>,
    pub logprob: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeMcpListToolsCompleted {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeMcpListToolsCompletedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeMcpListToolsFailed {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeMcpListToolsFailedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeMcpListToolsInProgress {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeMcpListToolsInProgressTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeOutputAudioBufferClearEvent {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeOutputAudioBufferClearEventTypeLiteral,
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
pub struct GenRealtimeRateLimitsUpdatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "rate_limits")]
    pub rateLimits: Vec<Box<GenRealtimeRateLimitsUpdatedEventRateLimit>>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRateLimitsUpdatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRateLimitsUpdatedEventRateLimit {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<GenRealtimeRateLimitsUpdatedEventRateLimitNameLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub remaining: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reset_seconds"
    )]
    pub resetSeconds: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Box<GenRealtimeRealtimeAudioConfigInput>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenRealtimeRealtimeAudioConfigOutput>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioConfigInput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "noise_reduction"
    )]
    pub noiseReduction: Optional<Box<GenRealtimeRealtimeAudioConfigInputNoiseReduction>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub transcription: Optional<Box<GenRealtimeAudioTranscription>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_detection"
    )]
    pub turnDetection: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioConfigInputNoiseReduction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strength: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioConfigOutput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub speed: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub voice: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioFormatsAudioPCM {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub rate: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenRealtimeRealtimeAudioFormatsAudioPCMTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioFormatsAudioPCMA {
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenRealtimeRealtimeAudioFormatsAudioPCMATypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioFormatsAudioPCMU {
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenRealtimeRealtimeAudioFormatsAudioPCMUTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioInputTurnDetectionSemanticVad {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "create_response"
    )]
    pub createResponse: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub eagerness: Optional<GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadEagernessLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "interrupt_response"
    )]
    pub interruptResponse: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioInputTurnDetectionServerVad {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeAudioInputTurnDetectionServerVadTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "create_response"
    )]
    pub createResponse: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "idle_timeout_ms"
    )]
    pub idleTimeoutMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "interrupt_response"
    )]
    pub interruptResponse: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prefix_padding_ms"
    )]
    pub prefixPaddingMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "silence_duration_ms"
    )]
    pub silenceDurationMs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub threshold: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenRealtimeRealtimeError {
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeErrorEvent {
    pub error: Box<GenRealtimeRealtimeError>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeErrorEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeFunctionTool {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenRealtimeRealtimeFunctionToolTypeLiteral>,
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
pub struct GenRealtimeRealtimeMcpProtocolError {
    pub code: i64,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeMcpProtocolErrorTypeLiteral,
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
pub struct GenRealtimeRealtimeMcpToolExecutionError {
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeMcpToolExecutionErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeMcphttpError {
    pub code: i64,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeMcphttpErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenRealtimeRealtimeReasoningEffortLiteral>,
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
pub struct GenRealtimeRealtimeResponseCreateAudioOutput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenRealtimeRealtimeResponseCreateAudioOutputOutput>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseCreateAudioOutputOutput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub voice: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseCreateMcpTool {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeResponseCreateMcpToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenRealtimeRealtimeResponseCreateMcpToolAllowedCallersItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools:
        Optional<Option<GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsValueUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub authorization: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_id"
    )]
    pub connectorId: Optional<GenRealtimeRealtimeResponseCreateMcpToolConnectorIdLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub headers: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "require_approval"
    )]
    pub requireApproval:
        Optional<Option<GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueUnion>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "server_description"
    )]
    pub serverDescription: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "server_url"
    )]
    pub serverUrl: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tunnel_id"
    )]
    pub tunnelId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsMcpToolFilter {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "read_only"
    )]
    pub readOnly: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_names"
    )]
    pub toolNames: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalMcpToolApprovalFilter {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub always: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub never: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeResponseCreateParams {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_modalities"
    )]
    pub outputModalities:
        Optional<Vec<GenRealtimeRealtimeResponseCreateParamsOutputModalitiesItemLiteral>>,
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
    pub tools: Optional<Vec<Value>>,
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
    pub cachedTokensDetails:
        Optional<Box<GenRealtimeRealtimeResponseUsageInputTokenDetailsCachedTokensDetails>>,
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
pub struct GenRealtimeRealtimeResponseUsageInputTokenDetailsCachedTokensDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_tokens"
    )]
    pub audioTokens: Optional<i64>,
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
pub struct GenRealtimeRealtimeServerEventConversationItemRetrieved {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: Value,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeServerEventConversationItemRetrievedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeServerEventOutputAudioBufferCleared {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeServerEventOutputAudioBufferClearedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeServerEventOutputAudioBufferStarted {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeServerEventOutputAudioBufferStartedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeServerEventOutputAudioBufferStopped {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeServerEventOutputAudioBufferStoppedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateRequest {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeSessionCreateRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenRealtimeRealtimeAudioConfig>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include: Optional<Vec<GenRealtimeRealtimeSessionCreateRequestIncludeItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensUnion>,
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
    pub prompt: Optional<Box<GenResponsesResponsePrompt>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenRealtimeRealtimeReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tracing: Optional<Option<GenRealtimeRealtimeSessionCreateRequestTracingValueUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<GenRealtimeRealtimeSessionCreateRequestTruncationUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateResponse {
    pub id: String,
    pub object: GenRealtimeRealtimeSessionCreateResponseObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeSessionCreateResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenRealtimeRealtimeSessionCreateResponseAudio>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include: Optional<Vec<GenRealtimeRealtimeSessionCreateResponseIncludeItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_modalities"
    )]
    pub outputModalities:
        Optional<Vec<GenRealtimeRealtimeSessionCreateResponseOutputModalitiesItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Box<GenResponsesResponsePrompt>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenRealtimeRealtimeReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tracing: Optional<Option<GenRealtimeRealtimeSessionCreateResponseTracingValueUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<GenRealtimeRealtimeSessionCreateResponseTruncationUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateResponseAudio {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Box<GenRealtimeRealtimeSessionCreateResponseAudioInput>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenRealtimeRealtimeSessionCreateResponseAudioOutput>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateResponseAudioInput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "noise_reduction"
    )]
    pub noiseReduction:
        Optional<Box<GenRealtimeRealtimeSessionCreateResponseAudioInputNoiseReduction>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub transcription: Optional<Box<GenRealtimeAudioTranscription>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_detection"
    )]
    pub turnDetection: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateResponseAudioInputNoiseReduction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strength: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateResponseAudioOutput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub speed: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub voice: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeSessionCreateResponseTracingTracingConfiguration {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group_id"
    )]
    pub groupId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workflow_name"
    )]
    pub workflowName: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeToolsConfigUnionMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeToolsConfigUnionMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenRealtimeRealtimeToolsConfigUnionMcpAllowedCallersItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub authorization: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_id"
    )]
    pub connectorId: Optional<GenRealtimeRealtimeToolsConfigUnionMcpConnectorIdLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub headers: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "require_approval"
    )]
    pub requireApproval: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "server_description"
    )]
    pub serverDescription: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "server_url"
    )]
    pub serverUrl: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tunnel_id"
    )]
    pub tunnelId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTracingConfigTracingConfiguration {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group_id"
    )]
    pub groupId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workflow_name"
    )]
    pub workflowName: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionAudio {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Box<GenRealtimeRealtimeTranscriptionSessionAudioInput>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionAudioInput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "noise_reduction"
    )]
    pub noiseReduction:
        Optional<Box<GenRealtimeRealtimeTranscriptionSessionAudioInputNoiseReduction>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub transcription: Optional<Box<GenRealtimeAudioTranscription>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_detection"
    )]
    pub turnDetection: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionAudioInputNoiseReduction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strength: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVad {
    #[serde(rename = "type")]
    pub wireType:
        GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "create_response"
    )]
    pub createResponse: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub eagerness: Optional<
        GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadEagernessLiteral,
    >,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "interrupt_response"
    )]
    pub interruptResponse: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVad {
    #[serde(rename = "type")]
    pub wireType:
        GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVadTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "create_response"
    )]
    pub createResponse: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "idle_timeout_ms"
    )]
    pub idleTimeoutMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "interrupt_response"
    )]
    pub interruptResponse: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prefix_padding_ms"
    )]
    pub prefixPaddingMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "silence_duration_ms"
    )]
    pub silenceDurationMs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub threshold: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionCreateRequest {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranscriptionSessionCreateRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenRealtimeRealtimeTranscriptionSessionAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include:
        Optional<Vec<GenRealtimeRealtimeTranscriptionSessionCreateRequestIncludeItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionCreateResponse {
    pub id: String,
    pub object: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranscriptionSessionCreateResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenRealtimeRealtimeTranscriptionSessionCreateResponseAudio>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include:
        Optional<Vec<GenRealtimeRealtimeTranscriptionSessionCreateResponseIncludeItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionCreateResponseAudio {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Box<GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInput>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "noise_reduction"
    )]
    pub noiseReduction: Optional<
        Box<GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInputNoiseReduction>,
    >,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub transcription: Optional<Box<GenRealtimeAudioTranscription>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_detection"
    )]
    pub turnDetection: Optional<Box<GenRealtimeRealtimeTranscriptionSessionTurnDetection>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInputNoiseReduction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strength: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranscriptionSessionTurnDetection {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prefix_padding_ms"
    )]
    pub prefixPaddingMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "silence_duration_ms"
    )]
    pub silenceDurationMs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub threshold: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationInputAudioBufferAppendEvent {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationInputAudioBufferAppendEventTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParam {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationInputTranscriptDeltaEvent {
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationInputTranscriptDeltaEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "elapsed_ms"
    )]
    pub elapsedMs: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationOutputAudioDeltaEvent {
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationOutputAudioDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub channels: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "elapsed_ms"
    )]
    pub elapsedMs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<GenRealtimeRealtimeTranslationOutputAudioDeltaEventFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sample_rate"
    )]
    pub sampleRate: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationOutputTranscriptDeltaEvent {
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationOutputTranscriptDeltaEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "elapsed_ms"
    )]
    pub elapsedMs: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSession {
    pub id: String,
    pub audio: Value,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub model: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionCloseEvent {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionCloseEventTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenRealtimeRealtimeTranslationSessionCloseEventParam {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionCloseEventParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionClosedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionClosedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenRealtimeRealtimeTranslationSession>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionCreatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionUpdateEvent {
    pub session: Box<GenRealtimeRealtimeTranslationSessionUpdateRequest>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionUpdateEventTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenRealtimeRealtimeTranslationSessionUpdateEventParam {
    pub session: Box<GenRealtimeRealtimeTranslationSessionUpdateRequestParam>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionUpdateEventParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenRealtimeRealtimeTranslationSessionUpdateRequestParam {
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub audio: Omittable<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionUpdatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenRealtimeRealtimeTranslationSession>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionUpdatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTruncationRetentionRatio {
    #[serde(rename = "retention_ratio")]
    pub retentionRatio: f64,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTruncationRetentionRatioTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "token_limits"
    )]
    pub tokenLimits: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseAudioDeltaEvent {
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
    pub wireType: GenRealtimeResponseAudioDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseAudioDoneEvent {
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
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseAudioDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseAudioTranscriptDeltaEvent {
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
    pub wireType: GenRealtimeResponseAudioTranscriptDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseAudioTranscriptDoneEvent {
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
    pub transcript: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseAudioTranscriptDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseCancelEvent {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseCancelEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_id"
    )]
    pub responseId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseContentPartAddedEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenRealtimeResponseContentPartAddedEventPart>,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseContentPartAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseContentPartAddedEventPart {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub transcript: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenRealtimeResponseContentPartAddedEventPartTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseContentPartDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenRealtimeResponseContentPartDoneEventPart>,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseContentPartDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseContentPartDoneEventPart {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub transcript: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenRealtimeResponseContentPartDoneEventPartTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseCreateEvent {
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseCreateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub response: Optional<Box<GenRealtimeRealtimeResponseCreateParams>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeResponseCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub response: Box<GenRealtimeRealtimeResponse>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeResponseCreatedEventTypeLiteral,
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
    pub item: Value,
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
    pub item: Value,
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
    pub session: Value,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeSessionCreatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeSessionUpdateEvent {
    pub session: Value,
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
    pub session: Value,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeSessionUpdatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsePrompt {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub variables: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceFunction {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceFunctionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceMcpTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicRealtimeConnectClientEventParam = PublicRealtimeConnectClientEventParamUnion;
pub type PublicRealtimeConversationItem = PublicRealtimeConversationItemUnion;
pub type PublicRealtimeNoiseReductionType = PublicRealtimeNoiseReductionTypeLiteral;
pub type PublicRealtimeRealtimeAudioFormats = PublicRealtimeRealtimeAudioFormatsUnion;
pub type PublicRealtimeRealtimeAudioInputTurnDetection =
    Option<PublicRealtimeRealtimeAudioInputTurnDetectionValueUnion>;
pub type PublicRealtimeRealtimeClientEvent = PublicRealtimeRealtimeClientEventUnion;
pub type PublicRealtimeRealtimeReasoningEffort = PublicRealtimeRealtimeReasoningEffortLiteral;
pub type PublicRealtimeRealtimeServerEvent = PublicRealtimeRealtimeServerEventUnion;
pub type PublicRealtimeRealtimeToolChoiceConfig = PublicRealtimeRealtimeToolChoiceConfigUnion;
pub type PublicRealtimeRealtimeToolsConfig = Vec<Value>;
pub type PublicRealtimeRealtimeToolsConfigUnion = PublicRealtimeRealtimeToolsConfigUnionUnion;
pub type PublicRealtimeRealtimeTracingConfig =
    Option<PublicRealtimeRealtimeTracingConfigValueUnion>;
pub type PublicRealtimeRealtimeTranscriptionSessionAudioInputTurnDetection =
    Option<PublicRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionValueUnion>;
pub type PublicRealtimeRealtimeTranslationClientEvent =
    PublicRealtimeRealtimeTranslationClientEventUnion;
pub type PublicRealtimeRealtimeTranslationServerEvent =
    PublicRealtimeRealtimeTranslationServerEventUnion;
pub type PublicRealtimeRealtimeTruncation = PublicRealtimeRealtimeTruncationUnion;
impl std::fmt::Debug for GenAudioTranscriptionLanguage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionLanguage { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeAudioTranscription {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeAudioTranscription { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeAudioTranscriptionDelayLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeAudioTranscriptionDelayLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationCreatedEventConversation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationCreatedEventConversation { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationCreatedEventConversationObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationCreatedEventConversationObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemAdded { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemAddedItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemAddedItemUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemAddedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemAddedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemCreateEventItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemCreateEventItemUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemCreatedEventItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemCreatedEventItemUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemDeleteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemDeleteEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemDeleteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemDeleteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemDeletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemDeletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemDeletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemDeletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemDone { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemDoneItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemDoneItemUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemInputAudioTranscriptionCompletedEvent { .. }")
    }
}
impl std::fmt::Debug
    for GenRealtimeConversationItemInputAudioTranscriptionCompletedEventTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeConversationItemInputAudioTranscriptionCompletedEventTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDuration { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDuration { .. }")} }
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDurationTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageDurationTypeLiteral { .. }")} }
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokens { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokens { .. }")} }
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokensTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageTranscriptTextUsageTokensTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageUnion
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeConversationItemInputAudioTranscriptionCompletedEventUsageUnion { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemInputAudioTranscriptionDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeConversationItemInputAudioTranscriptionDeltaEventTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemInputAudioTranscriptionFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionFailedEventError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemInputAudioTranscriptionFailedEventError { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeConversationItemInputAudioTranscriptionFailedEventTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionSegment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemInputAudioTranscriptionSegment { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemInputAudioTranscriptionSegmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemInputAudioTranscriptionSegmentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemRetrieveEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemRetrieveEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemRetrieveEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemRetrieveEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemTruncateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemTruncateEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemTruncateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemTruncateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemTruncatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemTruncatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeConversationItemTruncatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeConversationItemTruncatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferClearEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferClearEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferClearEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferClearEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferClearedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferClearedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferClearedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferClearedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferCommitEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferCommitEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferCommitEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferCommitEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferCommittedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferCommittedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferCommittedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferCommittedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferDtmfEventReceivedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferDtmfEventReceivedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferDtmfEventReceivedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferDtmfEventReceivedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferSpeechStartedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferSpeechStartedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferSpeechStartedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferSpeechStartedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferSpeechStoppedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferSpeechStoppedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferSpeechStoppedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferSpeechStoppedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferTimeoutTriggered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferTimeoutTriggered { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeInputAudioBufferTimeoutTriggeredTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeInputAudioBufferTimeoutTriggeredTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeLogProbProperties {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeLogProbProperties { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeMcpListToolsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeMcpListToolsCompleted { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeMcpListToolsCompletedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeMcpListToolsCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeMcpListToolsFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeMcpListToolsFailed { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeMcpListToolsFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeMcpListToolsFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeMcpListToolsInProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeMcpListToolsInProgress { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeMcpListToolsInProgressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeMcpListToolsInProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeOutputAudioBufferClearEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeOutputAudioBufferClearEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeOutputAudioBufferClearEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeOutputAudioBufferClearEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRateLimitsUpdatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRateLimitsUpdatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRateLimitsUpdatedEventRateLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRateLimitsUpdatedEventRateLimit { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRateLimitsUpdatedEventRateLimitNameLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRateLimitsUpdatedEventRateLimitNameLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRateLimitsUpdatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRateLimitsUpdatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfig { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfigInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfigInput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfigInputNoiseReduction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfigInputNoiseReduction { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfigOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfigOutput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfigOutputVoiceArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfigOutputVoiceArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioFormatsAudioPCM {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioFormatsAudioPCM { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioFormatsAudioPCMA {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioFormatsAudioPCMA { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioFormatsAudioPCMATypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioFormatsAudioPCMATypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioFormatsAudioPCMTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioFormatsAudioPCMTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioFormatsAudioPCMU {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioFormatsAudioPCMU { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioFormatsAudioPCMUTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioFormatsAudioPCMUTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioInputTurnDetectionSemanticVad {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioInputTurnDetectionSemanticVad { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadEagernessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadEagernessLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioInputTurnDetectionSemanticVadTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioInputTurnDetectionServerVad {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioInputTurnDetectionServerVad { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioInputTurnDetectionServerVadTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioInputTurnDetectionServerVadTypeLiteral { .. }")
    }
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
impl std::fmt::Debug for GenRealtimeRealtimeError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeError { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeErrorEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeErrorEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeErrorEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeErrorEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeFunctionTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeFunctionTool { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeFunctionToolTypeLiteral { .. }")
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
impl std::fmt::Debug for GenRealtimeRealtimeMcpProtocolError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpProtocolError { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpProtocolErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpProtocolErrorTypeLiteral { .. }")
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
impl std::fmt::Debug for GenRealtimeRealtimeMcpToolExecutionError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpToolExecutionError { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcpToolExecutionErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcpToolExecutionErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcphttpError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcphttpError { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeMcphttpErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeMcphttpErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeReasoning { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeReasoningEffortLiteral { .. }")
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
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateAudioOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateAudioOutput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateAudioOutputOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateAudioOutputOutput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateAudioOutputOutputVoiceArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateAudioOutputOutputVoiceArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateMcpTool { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateMcpToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsMcpToolFilter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsMcpToolFilter { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateMcpToolAllowedToolsValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpToolConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateMcpToolConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalMcpToolApprovalFilter
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalMcpToolApprovalFilter { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueArm1Literal { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateMcpToolRequireApprovalValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateMcpToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateMcpToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateParams {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateParams { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseCreateParamsOutputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseCreateParamsOutputModalitiesItemLiteral { .. }")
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
impl std::fmt::Debug for GenRealtimeRealtimeResponseUsageInputTokenDetailsCachedTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseUsageInputTokenDetailsCachedTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeResponseUsageOutputTokenDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeResponseUsageOutputTokenDetails { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventConversationItemRetrieved {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventConversationItemRetrieved { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventConversationItemRetrievedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventConversationItemRetrievedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventOutputAudioBufferCleared {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventOutputAudioBufferCleared { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventOutputAudioBufferClearedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventOutputAudioBufferClearedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventOutputAudioBufferStarted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventOutputAudioBufferStarted { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventOutputAudioBufferStartedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventOutputAudioBufferStartedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventOutputAudioBufferStopped {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventOutputAudioBufferStopped { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeServerEventOutputAudioBufferStoppedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeServerEventOutputAudioBufferStoppedTypeLiteral { .. }")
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
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestMaxOutputTokensUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestOutputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestOutputModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestTracingValueArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestTracingValueArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestTracingValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestTracingValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestTruncationArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestTruncationArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestTruncationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestTruncationUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseAudio { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseAudioInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseAudioInput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseAudioInputNoiseReduction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseAudioInputNoiseReduction { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseAudioOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseAudioOutput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseIncludeItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseMaxOutputTokensUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseOutputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseOutputModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseTracingTracingConfiguration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseTracingTracingConfiguration { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseTracingValueArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseTracingValueArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseTracingValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseTracingValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseTruncationArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseTruncationArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseTruncationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseTruncationUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeSessionCreateResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeSessionCreateResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeToolsConfigUnionMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeToolsConfigUnionMcp { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeToolsConfigUnionMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeToolsConfigUnionMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeToolsConfigUnionMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeToolsConfigUnionMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeToolsConfigUnionMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeToolsConfigUnionMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTracingConfigTracingConfiguration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTracingConfigTracingConfiguration { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionAudio { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionAudioInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionAudioInput { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionAudioInputNoiseReduction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionAudioInputNoiseReduction { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVad {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVad { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadEagernessLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadEagernessLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionSemanticVadTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVad {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVad { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVadTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionServerVadTypeLiteral { .. }")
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
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateResponseAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionCreateResponseAudio { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInput { .. }")
    }
}
impl std::fmt::Debug
    for GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInputNoiseReduction
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeTranscriptionSessionCreateResponseAudioInputNoiseReduction { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateResponseIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeTranscriptionSessionCreateResponseIncludeItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionCreateResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionCreateResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranscriptionSessionTurnDetection {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranscriptionSessionTurnDetection { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationInputAudioBufferAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationInputAudioBufferAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeRealtimeTranslationInputAudioBufferAppendEventParamTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationInputAudioBufferAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationInputAudioBufferAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationInputTranscriptDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationInputTranscriptDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationInputTranscriptDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationInputTranscriptDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationOutputAudioDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationOutputAudioDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationOutputAudioDeltaEventFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationOutputAudioDeltaEventFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationOutputAudioDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationOutputAudioDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationOutputTranscriptDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationOutputTranscriptDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationOutputTranscriptDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationOutputTranscriptDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSession { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCloseEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCloseEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCloseEventParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCloseEventParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCloseEventParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCloseEventParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCloseEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCloseEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionClosedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionClosedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionClosedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionClosedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdateEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdateEventParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdateEventParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdateEventParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdateEventParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdateRequestParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdateRequestParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionUpdatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionUpdatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTruncationRetentionRatio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTruncationRetentionRatio { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTruncationRetentionRatioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTruncationRetentionRatioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioTranscriptDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioTranscriptDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioTranscriptDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioTranscriptDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioTranscriptDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioTranscriptDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseAudioTranscriptDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseAudioTranscriptDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseCancelEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseCancelEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseCancelEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseCancelEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartAddedEventPart {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartAddedEventPart { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartAddedEventPartTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartAddedEventPartTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartDoneEventPart {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartDoneEventPart { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartDoneEventPartTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartDoneEventPartTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseContentPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseContentPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeResponseCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeResponseCreatedEventTypeLiteral { .. }")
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
impl std::fmt::Debug for GenRealtimeSessionUpdatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeSessionUpdatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePrompt {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePrompt { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceFunction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceFunctionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceMcp { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeConnectClientEventParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeConnectClientEventParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeConversationItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeConversationItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeNoiseReductionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeNoiseReductionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeAudioFormatsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeAudioFormatsUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeAudioInputTurnDetectionValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeAudioInputTurnDetectionValueUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeClientEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeClientEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeServerEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeServerEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeToolChoiceConfigArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeToolChoiceConfigArm0Literal { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeToolChoiceConfigUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeToolChoiceConfigUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeToolsConfigUnionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeToolsConfigUnionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeTracingConfigValueArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeTracingConfigValueArm0Literal { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeTracingConfigValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeTracingConfigValueUnion { .. }")
    }
}
impl std::fmt::Debug
    for PublicRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionValueUnion
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "PublicRealtimeRealtimeTranscriptionSessionAudioInputTurnDetectionValueUnion { .. }",
        )
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeTranslationClientEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeTranslationClientEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeTranslationServerEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeTranslationServerEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeTruncationArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeTruncationArm0Literal { .. }")
    }
}
impl std::fmt::Debug for PublicRealtimeRealtimeTruncationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicRealtimeRealtimeTruncationUnion { .. }")
    }
}
