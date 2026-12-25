// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use crate::Omittable;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaApplyPatchToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaApplyPatchToolTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaClockToolTypeLiteral {
    #[serde(rename = "clock")]
    Clock,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerToolTypeLiteral {
    #[serde(rename = "computer")]
    Computer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerUsePreviewToolEnvironmentLiteral {
    #[serde(rename = "windows")]
    Windows,
    #[serde(rename = "mac")]
    Mac,
    #[serde(rename = "linux")]
    Linux,
    #[serde(rename = "ubuntu")]
    Ubuntu,
    #[serde(rename = "browser")]
    Browser,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerUsePreviewToolTypeLiteral {
    #[serde(rename = "computer_use_preview")]
    ComputerUsePreview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolReferenceTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaEasyInputMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaEasyInputMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaEasyInputMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFileSearchToolRankingOptionsRankerLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default-2024-11-15")]
    Default20241115,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFileSearchToolTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionShellToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionShellToolTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionToolReferenceTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaHostedToolReferenceTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
    #[serde(rename = "clock")]
    Clock,
    #[serde(rename = "tool_search")]
    ToolSearch,
    #[serde(rename = "file_search")]
    FileSearch,
    #[serde(rename = "web_search")]
    WebSearch,
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
    #[serde(rename = "web_search_preview_2025_03_11")]
    WebSearchPreview20250311,
    #[serde(rename = "web_search_2025_08_26")]
    WebSearch20250826,
    #[serde(rename = "image_generation")]
    ImageGeneration,
    #[serde(rename = "computer")]
    Computer,
    #[serde(rename = "computer_use_preview")]
    ComputerUsePreview,
    #[serde(rename = "shell")]
    Shell,
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaMcpToolReferenceTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaNamespaceToolReferenceTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaNamespaceToolTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallTypeLiteral {
    #[serde(rename = "apply_patch_call")]
    ApplyPatchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseAudioDeltaEventTypeLiteral {
    #[serde(rename = "response.audio.delta")]
    ResponseAudioDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseAudioDoneEventTypeLiteral {
    #[serde(rename = "response.audio.done")]
    ResponseAudioDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseAudioTranscriptDeltaEventTypeLiteral {
    #[serde(rename = "response.audio.transcript.delta")]
    ResponseAudioTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseAudioTranscriptDoneEventTypeLiteral {
    #[serde(rename = "response.audio.transcript.done")]
    ResponseAudioTranscriptDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClientVideoReferenceExecutionLiteral {
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClientVideoReferenceTypeLiteral {
    #[serde(rename = "input_video_reference")]
    InputVideoReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClockCallOutputParamTypeLiteral {
    #[serde(rename = "clock_call_output")]
    ClockCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClockCallOutputTypeLiteral {
    #[serde(rename = "clock_call_output")]
    ClockCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClockCallParamTypeLiteral {
    #[serde(rename = "clock_call")]
    ClockCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseClockCallTypeLiteral {
    #[serde(rename = "clock_call")]
    ClockCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.delta")]
    ResponseCodeInterpreterCallCodeDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCodeInterpreterCallCodeDoneEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.done")]
    ResponseCodeInterpreterCallCodeDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCodeInterpreterCallCompletedEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.completed")]
    ResponseCodeInterpreterCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCodeInterpreterCallInProgressEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.in_progress")]
    ResponseCodeInterpreterCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCodeInterpreterCallInterpretingEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.interpreting")]
    ResponseCodeInterpreterCallInterpreting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCodeInterpreterToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "interpreting")]
    Interpreting,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCodeInterpreterToolCallTypeLiteral {
    #[serde(rename = "code_interpreter_call")]
    CodeInterpreterCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCompactionCompactingEventTypeLiteral {
    #[serde(rename = "response.compaction.compacting")]
    ResponseCompactionCompacting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCompactionItemParamTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCompactionItemTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCompletedEventTypeLiteral {
    #[serde(rename = "response.completed")]
    ResponseCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallOutputItemStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "in_progress")]
    InProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallOutputItemTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallOutputScreenshotTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallTypeLiteral {
    #[serde(rename = "computer_call")]
    ComputerCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseConfigurationUpdateItemParamReasoningEffortLiteral {
    #[serde(rename = "none")]
    None,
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
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseConfigurationUpdateItemParamTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseConfigurationUpdateItemReasoningEffortLiteral {
    #[serde(rename = "none")]
    None,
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
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseConfigurationUpdateItemTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartAddedEventTypeLiteral {
    #[serde(rename = "response.content_part.added")]
    ResponseContentPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartBufferAppendEventTypeLiteral {
    #[serde(rename = "content_part_buffer.append")]
    ContentPartBufferAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartBufferAppendedEventTypeLiteral {
    #[serde(rename = "content_part_buffer.appended")]
    ContentPartBufferAppended,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartBufferAudioTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartBufferCreateEventTypeLiteral {
    #[serde(rename = "content_part_buffer.create")]
    ContentPartBufferCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartBufferCreatedEventTypeLiteral {
    #[serde(rename = "content_part_buffer.created")]
    ContentPartBufferCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartBufferDeleteEventTypeLiteral {
    #[serde(rename = "content_part_buffer.delete")]
    ContentPartBufferDelete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartBufferDeletedEventTypeLiteral {
    #[serde(rename = "content_part_buffer.deleted")]
    ContentPartBufferDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartDoneEventTypeLiteral {
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCreatedEventTypeLiteral {
    #[serde(rename = "response.created")]
    ResponseCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCurrentTimeReminderParamTypeLiteral {
    #[serde(rename = "current_time_reminder")]
    CurrentTimeReminder,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCurrentTimeReminderTypeLiteral {
    #[serde(rename = "current_time_reminder")]
    CurrentTimeReminder,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallInputDeltaEventTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.delta")]
    ResponseCustomToolCallInputDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallInputDoneEventTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.done")]
    ResponseCustomToolCallInputDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallOutputItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallOutputItemTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallTypeLiteral {
    #[serde(rename = "custom_tool_call")]
    CustomToolCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseErrorCodeLiteral {
    #[serde(rename = "server_error")]
    ServerError,
    #[serde(rename = "rate_limit_exceeded")]
    RateLimitExceeded,
    #[serde(rename = "invalid_prompt")]
    InvalidPrompt,
    #[serde(rename = "data_residency_mismatch")]
    DataResidencyMismatch,
    #[serde(rename = "bio_policy")]
    BioPolicy,
    #[serde(rename = "misalignment_policy_violation")]
    MisalignmentPolicyViolation,
    #[serde(rename = "vector_store_timeout")]
    VectorStoreTimeout,
    #[serde(rename = "invalid_image")]
    InvalidImage,
    #[serde(rename = "invalid_image_format")]
    InvalidImageFormat,
    #[serde(rename = "invalid_base64_image")]
    InvalidBase64Image,
    #[serde(rename = "invalid_image_url")]
    InvalidImageUrl,
    #[serde(rename = "image_too_large")]
    ImageTooLarge,
    #[serde(rename = "image_too_small")]
    ImageTooSmall,
    #[serde(rename = "image_parse_error")]
    ImageParseError,
    #[serde(rename = "image_content_policy_violation")]
    ImageContentPolicyViolation,
    #[serde(rename = "invalid_image_mode")]
    InvalidImageMode,
    #[serde(rename = "image_file_too_large")]
    ImageFileTooLarge,
    #[serde(rename = "unsupported_image_media_type")]
    UnsupportedImageMediaType,
    #[serde(rename = "empty_image_file")]
    EmptyImageFile,
    #[serde(rename = "failed_to_download_image")]
    FailedToDownloadImage,
    #[serde(rename = "image_file_not_found")]
    ImageFileNotFound,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseErrorEventTypeLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFailedEventTypeLiteral {
    #[serde(rename = "response.failed")]
    ResponseFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFileSearchCallCompletedEventTypeLiteral {
    #[serde(rename = "response.file_search_call.completed")]
    ResponseFileSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFileSearchCallInProgressEventTypeLiteral {
    #[serde(rename = "response.file_search_call.in_progress")]
    ResponseFileSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFileSearchCallSearchingEventTypeLiteral {
    #[serde(rename = "response.file_search_call.searching")]
    ResponseFileSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFileSearchToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "searching")]
    Searching,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFileSearchToolCallTypeLiteral {
    #[serde(rename = "file_search_call")]
    FileSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionCallArgumentsDeltaEventTypeLiteral {
    #[serde(rename = "response.function_call_arguments.delta")]
    ResponseFunctionCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionCallArgumentsDoneEventTypeLiteral {
    #[serde(rename = "response.function_call_arguments.done")]
    ResponseFunctionCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallTypeLiteral {
    #[serde(rename = "shell_call")]
    ShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallOutputItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallOutputItemTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionWebSearchStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "searching")]
    Searching,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionWebSearchTypeLiteral {
    #[serde(rename = "web_search_call")]
    WebSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseHostedVideoReferenceExecutionLiteral {
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseHostedVideoReferenceTypeLiteral {
    #[serde(rename = "input_video_reference")]
    InputVideoReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseImageContextCompressionLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseImageGenCallCompletedEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.completed")]
    ResponseImageGenerationCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseImageGenCallGeneratingEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.generating")]
    ResponseImageGenerationCallGenerating,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseImageGenCallInProgressEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.in_progress")]
    ResponseImageGenerationCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseImageGenCallPartialImageEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.partial_image")]
    ResponseImageGenerationCallPartialImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInProgressEventTypeLiteral {
    #[serde(rename = "response.in_progress")]
    ResponseInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseIncompleteDetailsReasonLiteral {
    #[serde(rename = "max_output_tokens")]
    MaxOutputTokens,
    #[serde(rename = "max_messages")]
    MaxMessages,
    #[serde(rename = "content_filter")]
    ContentFilter,
    #[serde(rename = "steered")]
    Steered,
    #[serde(rename = "reasoning_deadline_exceeded")]
    ReasoningDeadlineExceeded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseIncompleteEventTypeLiteral {
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInjectCreatedEventTypeLiteral {
    #[serde(rename = "response.inject.created")]
    ResponseInjectCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInjectEventTypeLiteral {
    #[serde(rename = "response.inject")]
    ResponseInject,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInjectFailedEventErrorCodeLiteral {
    #[serde(rename = "response_already_completed")]
    ResponseAlreadyCompleted,
    #[serde(rename = "response_not_found")]
    ResponseNotFound,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInjectFailedEventTypeLiteral {
    #[serde(rename = "response.inject.failed")]
    ResponseInjectFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioFilePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioFilePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioFileTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioURLTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFileContentDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFileContentPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFileContentPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFileContentTypeLiteral {
    #[serde(rename = "input_file")]
    InputFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFileDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFilePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFilePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputFileTypeLiteral {
    #[serde(rename = "input_file")]
    InputFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputImageContentPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputImageContentPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputImageContentTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputImagePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputImagePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputImageTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemAdditionalToolsRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemAgentMessageTypeLiteral {
    #[serde(rename = "agent_message")]
    AgentMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemApplyPatchCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemApplyPatchCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemApplyPatchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemApplyPatchCallTypeLiteral {
    #[serde(rename = "apply_patch_call")]
    ApplyPatchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemCompactionTriggerTypeLiteral {
    #[serde(rename = "compaction_trigger")]
    CompactionTrigger,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemComputerCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemComputerCallOutputTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemFunctionCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemImageGenerationCallOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "gif")]
    Gif,
    #[serde(rename = "svg")]
    Svg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemImageGenerationCallQualityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
    #[serde(rename = "max")]
    Max,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemImageGenerationCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "generating")]
    Generating,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemItemReferenceTypeLiteral {
    #[serde(rename = "item_reference")]
    ItemReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMcpCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "calling")]
    Calling,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMultiAgentCallActionLiteral {
    #[serde(rename = "spawn_agent")]
    SpawnAgent,
    #[serde(rename = "interrupt_agent")]
    InterruptAgent,
    #[serde(rename = "list_agents")]
    ListAgents,
    #[serde(rename = "send_message")]
    SendMessage,
    #[serde(rename = "followup_task")]
    FollowupTask,
    #[serde(rename = "wait_agent")]
    WaitAgent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMultiAgentCallOutputActionLiteral {
    #[serde(rename = "spawn_agent")]
    SpawnAgent,
    #[serde(rename = "interrupt_agent")]
    InterruptAgent,
    #[serde(rename = "list_agents")]
    ListAgents,
    #[serde(rename = "send_message")]
    SendMessage,
    #[serde(rename = "followup_task")]
    FollowupTask,
    #[serde(rename = "wait_agent")]
    WaitAgent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMultiAgentCallOutputOutputTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMultiAgentCallOutputTypeLiteral {
    #[serde(rename = "multi_agent_call_output")]
    MultiAgentCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemMultiAgentCallTypeLiteral {
    #[serde(rename = "multi_agent_call")]
    MultiAgentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemShellCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemShellCallTypeLiteral {
    #[serde(rename = "shell_call")]
    ShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemToolSearchCallExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemToolSearchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputItemToolSearchCallTypeLiteral {
    #[serde(rename = "tool_search_call")]
    ToolSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTextContentPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTextContentPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTextContentTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTextPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTextPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTextTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTransformationActionLiteral {
    #[serde(rename = "removed")]
    Removed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTransformationReasonLiteral {
    #[serde(rename = "organization_mismatch")]
    OrganizationMismatch,
    #[serde(rename = "end_user_mismatch")]
    EndUserMismatch,
    #[serde(rename = "model_mismatch")]
    ModelMismatch,
    #[serde(rename = "prefix_mismatch")]
    PrefixMismatch,
    #[serde(rename = "turn_boundary")]
    TurnBoundary,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTransformationTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpCallArgumentsDeltaEventTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.delta")]
    ResponseMcpCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpCallArgumentsDoneEventTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.done")]
    ResponseMcpCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpCallCompletedEventTypeLiteral {
    #[serde(rename = "response.mcp_call.completed")]
    ResponseMcpCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpCallFailedEventTypeLiteral {
    #[serde(rename = "response.mcp_call.failed")]
    ResponseMcpCallFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpCallInProgressEventTypeLiteral {
    #[serde(rename = "response.mcp_call.in_progress")]
    ResponseMcpCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpListToolsCompletedEventTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.completed")]
    ResponseMcpListToolsCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpListToolsFailedEventTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.failed")]
    ResponseMcpListToolsFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpListToolsInProgressEventTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.in_progress")]
    ResponseMcpListToolsInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMediaUserMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMediaUserMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseObjectLiteral {
    #[serde(rename = "response")]
    Response,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemAddedEventTypeLiteral {
    #[serde(rename = "response.output_item.added")]
    ResponseOutputItemAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemAdditionalToolsRoleLiteral {
    #[serde(rename = "unknown")]
    Unknown,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "critic")]
    Critic,
    #[serde(rename = "discriminator")]
    Discriminator,
    #[serde(rename = "developer")]
    Developer,
    #[serde(rename = "tool")]
    Tool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemAgentMessageTypeLiteral {
    #[serde(rename = "agent_message")]
    AgentMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemDoneEventTypeLiteral {
    #[serde(rename = "response.output_item.done")]
    ResponseOutputItemDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemImageGenerationCallOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "gif")]
    Gif,
    #[serde(rename = "svg")]
    Svg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemImageGenerationCallQualityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
    #[serde(rename = "max")]
    Max,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemImageGenerationCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "generating")]
    Generating,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMcpCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "calling")]
    Calling,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMultiAgentCallActionLiteral {
    #[serde(rename = "spawn_agent")]
    SpawnAgent,
    #[serde(rename = "interrupt_agent")]
    InterruptAgent,
    #[serde(rename = "list_agents")]
    ListAgents,
    #[serde(rename = "send_message")]
    SendMessage,
    #[serde(rename = "followup_task")]
    FollowupTask,
    #[serde(rename = "wait_agent")]
    WaitAgent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMultiAgentCallOutputActionLiteral {
    #[serde(rename = "spawn_agent")]
    SpawnAgent,
    #[serde(rename = "interrupt_agent")]
    InterruptAgent,
    #[serde(rename = "list_agents")]
    ListAgents,
    #[serde(rename = "send_message")]
    SendMessage,
    #[serde(rename = "followup_task")]
    FollowupTask,
    #[serde(rename = "wait_agent")]
    WaitAgent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMultiAgentCallOutputTypeLiteral {
    #[serde(rename = "multi_agent_call_output")]
    MultiAgentCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemMultiAgentCallTypeLiteral {
    #[serde(rename = "multi_agent_call")]
    MultiAgentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputItemProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputRefusalTypeLiteral {
    #[serde(rename = "refusal")]
    Refusal,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral
{
    #[serde(rename = "container_file_citation")]
    ContainerFileCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral {
    #[serde(rename = "file_citation")]
    FileCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral {
    #[serde(rename = "file_path")]
    FilePath,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral {
    #[serde(rename = "url_citation")]
    UrlCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputTextAnnotationAddedEventTypeLiteral {
    #[serde(rename = "response.output_text.annotation.added")]
    ResponseOutputTextAnnotationAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputTextTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsePromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsePromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsePromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseQueuedEventTypeLiteral {
    #[serde(rename = "response.queued")]
    ResponseQueued,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningDeadlineParamReasonLiteral {
    #[serde(rename = "activated")]
    Activated,
    #[serde(rename = "turn_start")]
    TurnStart,
    #[serde(rename = "updated")]
    Updated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningDeadlineParamTypeLiteral {
    #[serde(rename = "reasoning_deadline")]
    ReasoningDeadline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningDeadlineReasonLiteral {
    #[serde(rename = "activated")]
    Activated,
    #[serde(rename = "turn_start")]
    TurnStart,
    #[serde(rename = "updated")]
    Updated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningDeadlineTypeLiteral {
    #[serde(rename = "reasoning_deadline")]
    ReasoningDeadline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningEffortLiteral {
    #[serde(rename = "none")]
    None,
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
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningItemContentTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningItemSummaryTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningItemTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryPartAddedEventPartTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryPartAddedEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.added")]
    ResponseReasoningSummaryPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryPartDoneEventPartTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryPartDoneEventStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryPartDoneEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.done")]
    ResponseReasoningSummaryPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryTextDeltaEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.delta")]
    ResponseReasoningSummaryTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryTextDoneEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.done")]
    ResponseReasoningSummaryTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningTextDeltaEventTypeLiteral {
    #[serde(rename = "response.reasoning_text.delta")]
    ResponseReasoningTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningTextDoneEventTypeLiteral {
    #[serde(rename = "response.reasoning_text.done")]
    ResponseReasoningTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseRefusalDeltaEventTypeLiteral {
    #[serde(rename = "response.refusal.delta")]
    ResponseRefusalDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseRefusalDoneEventTypeLiteral {
    #[serde(rename = "response.refusal.done")]
    ResponseRefusalDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReturnedInputAudioTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReturnedVideoReferenceExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReturnedVideoReferenceTypeLiteral {
    #[serde(rename = "input_video_reference")]
    InputVideoReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseServiceTierValueLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "scale")]
    Scale,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseShellCallCommandAddedEventTypeLiteral {
    #[serde(rename = "response.shell_call_command.added")]
    ResponseShellCallCommandAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseShellCallCommandDeltaEventTypeLiteral {
    #[serde(rename = "response.shell_call_command.delta")]
    ResponseShellCallCommandDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseShellCallCommandDoneEventTypeLiteral {
    #[serde(rename = "response.shell_call_command.done")]
    ResponseShellCallCommandDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseShellCallOutputContentDeltaEventTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.delta")]
    ResponseShellCallOutputContentDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseShellCallOutputContentDoneEventTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.done")]
    ResponseShellCallOutputContentDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerAcceptedEventTypeLiteral {
    #[serde(rename = "response.steer.accepted")]
    ResponseSteerAccepted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerEventTypeLiteral {
    #[serde(rename = "response.steer")]
    ResponseSteer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerFailedEventErrorTypeLiteral {
    #[serde(rename = "invalid_request_error")]
    InvalidRequestError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerFailedEventTypeLiteral {
    #[serde(rename = "response.steer.failed")]
    ResponseSteerFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerPendingEventTypeLiteral {
    #[serde(rename = "response.steer.pending")]
    ResponseSteerPending,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputComputerCallOutputTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputShellCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputToolSearchOutputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseSteerRequiredInputToolSearchOutputTypeLiteral {
    #[serde(rename = "tool_search_output")]
    ToolSearchOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseTextConfigVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseTextDeltaEventTypeLiteral {
    #[serde(rename = "response.output_text.delta")]
    ResponseOutputTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseTextDoneEventTypeLiteral {
    #[serde(rename = "response.output_text.done")]
    ResponseOutputTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolAudioPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolAudioPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolAudioTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchCallExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchCallTypeLiteral {
    #[serde(rename = "tool_search_call")]
    ToolSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemParamExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemParamTypeLiteral {
    #[serde(rename = "tool_search_output")]
    ToolSearchOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemTypeLiteral {
    #[serde(rename = "tool_search_output")]
    ToolSearchOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMediaPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMediaPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallInputTypeLiteral {
    #[serde(rename = "video_metadata_call")]
    VideoMetadataCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallOutputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallOutputInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallOutputInputTypeLiteral {
    #[serde(rename = "video_metadata_call_output")]
    VideoMetadataCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallOutputTypeLiteral {
    #[serde(rename = "video_metadata_call_output")]
    VideoMetadataCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoMetadataCallTypeLiteral {
    #[serde(rename = "video_metadata_call")]
    VideoMetadataCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallInputModalitiesItemLiteral {
    #[serde(rename = "frames")]
    Frames,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallInputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallInputTypeLiteral {
    #[serde(rename = "video_read_call")]
    VideoReadCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallModalitiesItemLiteral {
    #[serde(rename = "frames")]
    Frames,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallOutputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallOutputInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallOutputInputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallOutputInputTypeLiteral {
    #[serde(rename = "video_read_call_output")]
    VideoReadCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallOutputTypeLiteral {
    #[serde(rename = "video_read_call_output")]
    VideoReadCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadCallTypeLiteral {
    #[serde(rename = "video_read_call")]
    VideoReadCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadToolExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseVideoReadToolTypeLiteral {
    #[serde(rename = "video_read")]
    VideoRead,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebSearchCallCompletedEventTypeLiteral {
    #[serde(rename = "response.web_search_call.completed")]
    ResponseWebSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebSearchCallInProgressEventTypeLiteral {
    #[serde(rename = "response.web_search_call.in_progress")]
    ResponseWebSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebSearchCallSearchingEventTypeLiteral {
    #[serde(rename = "response.web_search_call.searching")]
    ResponseWebSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral
{
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral
{
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebsocketUserMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebsocketUserMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseWebsocketUserMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral {
    #[serde(rename = "soonest")]
    Soonest,
    #[serde(rename = "2h")]
    Value2h,
    #[serde(rename = "8h")]
    Value8h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateImageContextCompressionLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreatePromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateReasoningEffortLiteral {
    #[serde(rename = "none")]
    None,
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
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesClientEventResponseCreateTypeLiteral {
    #[serde(rename = "response.create")]
    ResponseCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDeltaTypeLiteral {
    #[serde(rename = "response.audio.transcript.delta")]
    ResponseAudioTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDoneTypeLiteral {
    #[serde(rename = "response.audio.transcript.done")]
    ResponseAudioTranscriptDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseAudioWsDeltaTypeLiteral {
    #[serde(rename = "response.audio.delta")]
    ResponseAudioDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseAudioWsDoneTypeLiteral {
    #[serde(rename = "response.audio.done")]
    ResponseAudioDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDeltaTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.delta")]
    ResponseCodeInterpreterCallCodeDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDoneTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.done")]
    ResponseCodeInterpreterCallCodeDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgressTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.in_progress")]
    ResponseCodeInterpreterCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompletedTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.completed")]
    ResponseCodeInterpreterCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpretingTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.interpreting")]
    ResponseCodeInterpreterCallInterpreting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompactingTypeLiteral {
    #[serde(rename = "response.compaction.compacting")]
    ResponseCompactionCompacting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseContentPartWsAddedTypeLiteral {
    #[serde(rename = "response.content_part.added")]
    ResponseContentPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseContentPartWsDoneTypeLiteral {
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDeltaTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.delta")]
    ResponseCustomToolCallInputDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDoneTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.done")]
    ResponseCustomToolCallInputDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgressTypeLiteral {
    #[serde(rename = "response.file_search_call.in_progress")]
    ResponseFileSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompletedTypeLiteral {
    #[serde(rename = "response.file_search_call.completed")]
    ResponseFileSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearchingTypeLiteral {
    #[serde(rename = "response.file_search_call.searching")]
    ResponseFileSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDeltaTypeLiteral {
    #[serde(rename = "response.function_call_arguments.delta")]
    ResponseFunctionCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDoneTypeLiteral {
    #[serde(rename = "response.function_call_arguments.done")]
    ResponseFunctionCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgressTypeLiteral {
    #[serde(rename = "response.image_generation_call.in_progress")]
    ResponseImageGenerationCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImageTypeLiteral {
    #[serde(rename = "response.image_generation_call.partial_image")]
    ResponseImageGenerationCallPartialImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompletedTypeLiteral {
    #[serde(rename = "response.image_generation_call.completed")]
    ResponseImageGenerationCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGeneratingTypeLiteral {
    #[serde(rename = "response.image_generation_call.generating")]
    ResponseImageGenerationCallGenerating,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseInWsProgressTypeLiteral {
    #[serde(rename = "response.in_progress")]
    ResponseInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDeltaTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.delta")]
    ResponseMcpCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDoneTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.done")]
    ResponseMcpCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgressTypeLiteral {
    #[serde(rename = "response.mcp_call.in_progress")]
    ResponseMcpCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompletedTypeLiteral {
    #[serde(rename = "response.mcp_call.completed")]
    ResponseMcpCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailedTypeLiteral {
    #[serde(rename = "response.mcp_call.failed")]
    ResponseMcpCallFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgressTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.in_progress")]
    ResponseMcpListToolsInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompletedTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.completed")]
    ResponseMcpListToolsCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailedTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.failed")]
    ResponseMcpListToolsFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAddedTypeLiteral {
    #[serde(rename = "response.output_item.added")]
    ResponseOutputItemAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDoneTypeLiteral {
    #[serde(rename = "response.output_item.done")]
    ResponseOutputItemDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAddedTypeLiteral {
    #[serde(rename = "response.output_text.annotation.added")]
    ResponseOutputTextAnnotationAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAddedTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.added")]
    ResponseReasoningSummaryPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.done")]
    ResponseReasoningSummaryPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDeltaTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.delta")]
    ResponseReasoningSummaryTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDoneTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.done")]
    ResponseReasoningSummaryTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDeltaTypeLiteral {
    #[serde(rename = "response.reasoning_text.delta")]
    ResponseReasoningTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDoneTypeLiteral {
    #[serde(rename = "response.reasoning_text.done")]
    ResponseReasoningTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseRefusalWsDeltaTypeLiteral {
    #[serde(rename = "response.refusal.delta")]
    ResponseRefusalDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseRefusalWsDoneTypeLiteral {
    #[serde(rename = "response.refusal.done")]
    ResponseRefusalDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAddedTypeLiteral {
    #[serde(rename = "response.shell_call_command.added")]
    ResponseShellCallCommandAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDeltaTypeLiteral {
    #[serde(rename = "response.shell_call_command.delta")]
    ResponseShellCallCommandDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDoneTypeLiteral {
    #[serde(rename = "response.shell_call_command.done")]
    ResponseShellCallCommandDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDeltaTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.delta")]
    ResponseShellCallOutputContentDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDoneTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.done")]
    ResponseShellCallOutputContentDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseTextWsDeltaTypeLiteral {
    #[serde(rename = "response.output_text.delta")]
    ResponseOutputTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseTextWsDoneTypeLiteral {
    #[serde(rename = "response.output_text.done")]
    ResponseOutputTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgressTypeLiteral {
    #[serde(rename = "response.web_search_call.in_progress")]
    ResponseWebSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompletedTypeLiteral {
    #[serde(rename = "response.web_search_call.completed")]
    ResponseWebSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearchingTypeLiteral {
    #[serde(rename = "response.web_search_call.searching")]
    ResponseWebSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWsCompletedTypeLiteral {
    #[serde(rename = "response.completed")]
    ResponseCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWsCreatedTypeLiteral {
    #[serde(rename = "response.created")]
    ResponseCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWsErrorTypeLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWsFailedTypeLiteral {
    #[serde(rename = "response.failed")]
    ResponseFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWsIncompleteTypeLiteral {
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsesServerEventBetaResponseWsQueuedTypeLiteral {
    #[serde(rename = "response.queued")]
    ResponseQueued,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaSkillReferenceTypeLiteral {
    #[serde(rename = "skill_reference")]
    SkillReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceAllowedModeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceAllowedTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceApplyPatchTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceCustomTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceShellTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolChoiceTypesTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
    #[serde(rename = "computer")]
    Computer,
    #[serde(rename = "computer_use_preview")]
    ComputerUsePreview,
    #[serde(rename = "computer_use")]
    ComputerUse,
    #[serde(rename = "web_search_preview_2025_03_11")]
    WebSearchPreview20250311,
    #[serde(rename = "image_generation")]
    ImageGeneration,
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionFunctionAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "gif")]
    Gif,
    #[serde(rename = "svg")]
    Svg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationQualityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
    #[serde(rename = "max")]
    Max,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationSvgReasoningEffortLiteral {
    #[serde(rename = "none")]
    None,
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
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionMcpConnectorIdLiteral {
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
pub enum GenBetaBetaToolDefinitionMcpRequireApprovalValueArm1Literal {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "never")]
    Never,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolDefinitionProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "gif")]
    Gif,
    #[serde(rename = "svg")]
    Svg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationQualityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
    #[serde(rename = "max")]
    Max,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationSvgReasoningEffortLiteral {
    #[serde(rename = "none")]
    None,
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
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolLocalShellTypeLiteral {
    #[serde(rename = "local_shell")]
    LocalShell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolMcpConnectorIdLiteral {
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
pub enum GenBetaBetaToolMcpRequireApprovalValueArm1Literal {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "never")]
    Never,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolSearchOutputNamespaceToolTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolSearchToolExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolSearchToolTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolTypeLiteral {
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
    #[serde(rename = "web_search_preview_2025_03_11")]
    WebSearchPreview20250311,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolUserLocationTypeLiteral {
    #[serde(rename = "approximate")]
    Approximate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchToolSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchToolSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchToolTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
    #[serde(rename = "web_search_2025_08_26")]
    WebSearch20250826,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchToolUserLocationTypeLiteral {
    #[serde(rename = "approximate")]
    Approximate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaCodeInterpreterToolTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentEnvironmentResourceNoneTypeLiteral {
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentEnvironmentResourceOpenAIHostedContainerSizeLiteral {
    #[serde(rename = "small")]
    Small,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "large")]
    Large,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetworkAccessLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "restricted")]
    Restricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentEnvironmentResourceOpenAIHostedTypeLiteral {
    #[serde(rename = "openai_hosted")]
    OpenaiHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentEnvironmentResourceSelfHostedTypeLiteral {
    #[serde(rename = "self_hosted")]
    SelfHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentParamEnvironmentParamNoneTypeLiteral {
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentParamEnvironmentParamOpenAIHostedContainerSizeLiteral {
    #[serde(rename = "small")]
    Small,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "large")]
    Large,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetworkAccessLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "restricted")]
    Restricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentParamEnvironmentParamOpenAIHostedTypeLiteral {
    #[serde(rename = "openai_hosted")]
    OpenaiHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaEnvironmentParamEnvironmentParamSelfHostedTypeLiteral {
    #[serde(rename = "self_hosted")]
    SelfHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaFileSearchToolFileSearchRankingOptionsRankerLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default_2024_08_21")]
    Default20240821,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaFileSearchToolTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaBetaResponseStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaBetaServiceTierValueLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "scale")]
    Scale,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaBetaToolChoiceOptionsLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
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
pub enum GenBetaBetaResponseCustomToolCallOutputItemOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseCustomToolCallOutputItemOutputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseCustomToolCallOutputOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseCustomToolCallOutputOutputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseFunctionToolCallOutputItemOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionToolCallOutputItemOutputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseInstructionsUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseInstructionsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationValueUnion {
    Alternative1(Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitation>),
    Alternative2(Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitation>),
    Alternative3(
        Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation>,
    ),
    Alternative4(Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePath>),
}

impl<'de> Deserialize<'de>
    for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationValueUnion
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitation>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitation>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePath>,
        >(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseSteerEventInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseSteerEventInputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseSteerFailedEventSteerInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseSteerFailedEventSteerInputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseVideoMetadataCallOutputInputOutputUnion {
    Alternative1(Box<GenBetaBetaResponseVideoMetadataInput>),
    Alternative2(String),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseVideoMetadataCallOutputInputOutputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoMetadataInput>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseVideoReadCallOutputInputOutputUnion {
    Alternative1(Box<GenBetaBetaResponseVideoMediaInput>),
    Alternative2(String),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseVideoReadCallOutputInputOutputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoMediaInput>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseWebsocketUserMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseWebsocketUserMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaToolReferenceEntryReferenceUnion {
    Alternative1(Box<GenBetaBetaFunctionToolReference>),
    Alternative2(Box<GenBetaBetaCustomToolReference>),
    Alternative3(Box<GenBetaBetaNamespaceToolReference>),
    Alternative4(Box<GenBetaBetaMcpToolReference>),
    Alternative5(Box<GenBetaBetaHostedToolReference>),
}

impl<'de> Deserialize<'de> for GenBetaBetaToolReferenceEntryReferenceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFunctionToolReference>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaCustomToolReference>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaNamespaceToolReference>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaMcpToolReference>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaHostedToolReference>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseOutputItemUnion {
    Alternative1(Box<GenBetaBetaResponseOutputMessage>),
    Alternative2(Box<GenBetaBetaResponseFileSearchToolCall>),
    Alternative3(Box<GenBetaBetaResponseFunctionToolCall>),
    Alternative4(Box<GenBetaBetaResponseFunctionToolCallOutputItem>),
    Alternative5(Box<GenBetaBetaResponseOutputItemAgentMessage>),
    Alternative6(Box<GenBetaBetaResponseOutputItemMultiAgentCall>),
    Alternative7(Box<GenBetaBetaResponseOutputItemMultiAgentCallOutput>),
    Alternative8(Box<GenBetaBetaResponseFunctionWebSearch>),
    Alternative9(Box<GenBetaBetaResponseComputerToolCall>),
    Alternative10(Box<GenBetaBetaResponseComputerToolCallOutputItem>),
    Alternative11(Box<GenBetaBetaResponseReasoningItem>),
    Alternative12(Box<GenBetaBetaResponseReasoningDeadline>),
    Alternative13(Box<GenBetaBetaResponseCurrentTimeReminder>),
    Alternative14(Box<GenBetaBetaResponseClockCall>),
    Alternative15(Box<GenBetaBetaResponseClockCallOutput>),
    Alternative16(Box<GenBetaBetaResponseOutputItemProgram>),
    Alternative17(Box<GenBetaBetaResponseOutputItemProgramOutput>),
    Alternative18(Box<GenBetaBetaResponseToolSearchCall>),
    Alternative19(Box<GenBetaBetaResponseToolSearchOutputItem>),
    Alternative20(Box<GenBetaBetaResponseOutputItemAdditionalTools>),
    Alternative21(Box<GenBetaBetaResponseCompactionItem>),
    Alternative22(Box<GenBetaBetaResponseOutputItemImageGenerationCall>),
    Alternative23(Box<GenBetaBetaResponseCodeInterpreterToolCall>),
    Alternative24(Box<GenBetaBetaResponseOutputItemLocalShellCall>),
    Alternative25(Box<GenBetaBetaResponseOutputItemLocalShellCallOutput>),
    Alternative26(Box<GenBetaBetaResponseFunctionShellToolCall>),
    Alternative27(Box<GenBetaBetaResponseFunctionShellToolCallOutput>),
    Alternative28(Box<GenBetaBetaResponseApplyPatchToolCall>),
    Alternative29(Box<GenBetaBetaResponseApplyPatchToolCallOutput>),
    Alternative30(Box<GenBetaBetaResponseOutputItemMcpCall>),
    Alternative31(Box<GenBetaBetaResponseOutputItemMcpListTools>),
    Alternative32(Box<GenBetaBetaResponseOutputItemMcpApprovalRequest>),
    Alternative33(Box<GenBetaBetaResponseOutputItemMcpApprovalResponse>),
    Alternative34(Box<GenBetaBetaResponseCustomToolCall>),
    Alternative35(Box<GenBetaBetaResponseCustomToolCallOutputItem>),
    Alternative36(Box<GenBetaBetaResponseVideoMetadataCall>),
    Alternative37(Box<GenBetaBetaResponseVideoMetadataCallOutput>),
    Alternative38(Box<GenBetaBetaResponseVideoReadCall>),
    Alternative39(Box<GenBetaBetaResponseVideoReadCallOutput>),
    Alternative40(Box<GenBetaBetaResponseConfigurationUpdateItem>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseOutputItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputMessage>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCall>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemAgentMessage>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemMultiAgentCall>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseOutputItemMultiAgentCallOutput>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionWebSearch>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseComputerToolCall>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseComputerToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningItem>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningDeadline>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCurrentTimeReminder>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCall>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCallOutput>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemProgram>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemProgramOutput>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseToolSearchCall>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseToolSearchOutputItem>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemAdditionalTools>>(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCompactionItem>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseOutputItemImageGenerationCall>>(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemLocalShellCall>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseOutputItemLocalShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionShellToolCall>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionShellToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCall>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallOutput>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemMcpCall>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemMcpListTools>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseOutputItemMcpApprovalRequest>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseOutputItemMcpApprovalResponse>>(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCall>>(&value) {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutputItem>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoMetadataCall>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoMetadataCallOutput>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadCall>>(&value) {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadCallOutput>>(&value) {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseConfigurationUpdateItem>>(&value) {
            return Ok(Self::Alternative40(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseReturnedInputContentUnion {
    Alternative1(Box<GenBetaBetaResponseInputText>),
    Alternative2(Box<GenBetaBetaResponseInputImage>),
    Alternative3(Box<GenBetaBetaResponseInputFile>),
    Alternative4(Box<GenBetaBetaResponseReturnedInputAudio>),
    Alternative5(Box<GenBetaBetaResponseReturnedVideoReference>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseReturnedInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputImage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputFile>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReturnedInputAudio>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReturnedVideoReference>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseSteerInputContentUnion {
    Alternative1(Box<GenBetaBetaResponseInputTextContent>),
    Alternative2(Box<GenBetaBetaResponseInputImageContent>),
    Alternative3(Box<GenBetaBetaResponseInputFileContent>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseSteerInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputTextContent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputImageContent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputFileContent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseSteerInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseSteerInputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseSteerRequiredInputUnion {
    Alternative1(Box<GenBetaBetaResponseSteerRequiredInputFunctionCallOutput>),
    Alternative2(Box<GenBetaBetaResponseSteerRequiredInputCustomToolCallOutput>),
    Alternative3(Box<GenBetaBetaResponseSteerRequiredInputComputerCallOutput>),
    Alternative4(Box<GenBetaBetaResponseSteerRequiredInputShellCallOutput>),
    Alternative5(Box<GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutput>),
    Alternative6(Box<GenBetaBetaResponseSteerRequiredInputToolSearchOutput>),
    Alternative7(Box<GenBetaBetaResponseSteerRequiredInputMcpApprovalResponse>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseSteerRequiredInputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseSteerRequiredInputFunctionCallOutput>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseSteerRequiredInputCustomToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseSteerRequiredInputComputerCallOutput>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseSteerRequiredInputShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutput>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseSteerRequiredInputToolSearchOutput>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseSteerRequiredInputMcpApprovalResponse>>(&value)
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
pub enum PublicBetaBetaResponseStreamEventUnion {
    Alternative1(Box<GenBetaBetaResponseAudioDeltaEvent>),
    Alternative2(Box<GenBetaBetaResponseAudioDoneEvent>),
    Alternative3(Box<GenBetaBetaResponseAudioTranscriptDeltaEvent>),
    Alternative4(Box<GenBetaBetaResponseAudioTranscriptDoneEvent>),
    Alternative5(Box<GenBetaBetaResponseCodeInterpreterCallCodeDeltaEvent>),
    Alternative6(Box<GenBetaBetaResponseCodeInterpreterCallCodeDoneEvent>),
    Alternative7(Box<GenBetaBetaResponseCodeInterpreterCallCompletedEvent>),
    Alternative8(Box<GenBetaBetaResponseCodeInterpreterCallInProgressEvent>),
    Alternative9(Box<GenBetaBetaResponseCodeInterpreterCallInterpretingEvent>),
    Alternative10(Box<GenBetaBetaResponseCompactionCompactingEvent>),
    Alternative11(Box<GenBetaBetaResponseCompletedEvent>),
    Alternative12(Box<GenBetaBetaResponseContentPartAddedEvent>),
    Alternative13(Box<GenBetaBetaResponseContentPartDoneEvent>),
    Alternative14(Box<GenBetaBetaResponseCreatedEvent>),
    Alternative15(Box<GenBetaBetaResponseErrorEvent>),
    Alternative16(Box<GenBetaBetaResponseFileSearchCallCompletedEvent>),
    Alternative17(Box<GenBetaBetaResponseFileSearchCallInProgressEvent>),
    Alternative18(Box<GenBetaBetaResponseFileSearchCallSearchingEvent>),
    Alternative19(Box<GenBetaBetaResponseFunctionCallArgumentsDeltaEvent>),
    Alternative20(Box<GenBetaBetaResponseFunctionCallArgumentsDoneEvent>),
    Alternative21(Box<GenBetaBetaResponseShellCallCommandAddedEvent>),
    Alternative22(Box<GenBetaBetaResponseShellCallCommandDeltaEvent>),
    Alternative23(Box<GenBetaBetaResponseShellCallCommandDoneEvent>),
    Alternative24(Box<GenBetaBetaResponseShellCallOutputContentDeltaEvent>),
    Alternative25(Box<GenBetaBetaResponseShellCallOutputContentDoneEvent>),
    Alternative26(Box<GenBetaBetaResponseInProgressEvent>),
    Alternative27(Box<GenBetaBetaResponseFailedEvent>),
    Alternative28(Box<GenBetaBetaResponseIncompleteEvent>),
    Alternative29(Box<GenBetaBetaResponseOutputItemAddedEvent>),
    Alternative30(Box<GenBetaBetaResponseOutputItemDoneEvent>),
    Alternative31(Box<GenBetaBetaResponseReasoningSummaryPartAddedEvent>),
    Alternative32(Box<GenBetaBetaResponseReasoningSummaryPartDoneEvent>),
    Alternative33(Box<GenBetaBetaResponseReasoningSummaryTextDeltaEvent>),
    Alternative34(Box<GenBetaBetaResponseReasoningSummaryTextDoneEvent>),
    Alternative35(Box<GenBetaBetaResponseReasoningTextDeltaEvent>),
    Alternative36(Box<GenBetaBetaResponseReasoningTextDoneEvent>),
    Alternative37(Box<GenBetaBetaResponseRefusalDeltaEvent>),
    Alternative38(Box<GenBetaBetaResponseRefusalDoneEvent>),
    Alternative39(Box<GenBetaBetaResponseTextDeltaEvent>),
    Alternative40(Box<GenBetaBetaResponseTextDoneEvent>),
    Alternative41(Box<GenBetaBetaResponseWebSearchCallCompletedEvent>),
    Alternative42(Box<GenBetaBetaResponseWebSearchCallInProgressEvent>),
    Alternative43(Box<GenBetaBetaResponseWebSearchCallSearchingEvent>),
    Alternative44(Box<GenBetaBetaResponseImageGenCallCompletedEvent>),
    Alternative45(Box<GenBetaBetaResponseImageGenCallGeneratingEvent>),
    Alternative46(Box<GenBetaBetaResponseImageGenCallInProgressEvent>),
    Alternative47(Box<GenBetaBetaResponseImageGenCallPartialImageEvent>),
    Alternative48(Box<GenBetaBetaResponseMcpCallArgumentsDeltaEvent>),
    Alternative49(Box<GenBetaBetaResponseMcpCallArgumentsDoneEvent>),
    Alternative50(Box<GenBetaBetaResponseMcpCallCompletedEvent>),
    Alternative51(Box<GenBetaBetaResponseMcpCallFailedEvent>),
    Alternative52(Box<GenBetaBetaResponseMcpCallInProgressEvent>),
    Alternative53(Box<GenBetaBetaResponseMcpListToolsCompletedEvent>),
    Alternative54(Box<GenBetaBetaResponseMcpListToolsFailedEvent>),
    Alternative55(Box<GenBetaBetaResponseMcpListToolsInProgressEvent>),
    Alternative56(Box<GenBetaBetaResponseOutputTextAnnotationAddedEvent>),
    Alternative57(Box<GenBetaBetaResponseQueuedEvent>),
    Alternative58(Box<GenBetaBetaResponseCustomToolCallInputDeltaEvent>),
    Alternative59(Box<GenBetaBetaResponseCustomToolCallInputDoneEvent>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseStreamEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseAudioDeltaEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseAudioDoneEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseAudioTranscriptDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseAudioTranscriptDoneEvent>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterCallCodeDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterCallCodeDoneEvent>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterCallInterpretingEvent>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCompactionCompactingEvent>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCompletedEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseContentPartAddedEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseContentPartDoneEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCreatedEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseErrorEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFileSearchCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFileSearchCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFileSearchCallSearchingEvent>>(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionCallArgumentsDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionCallArgumentsDoneEvent>>(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseShellCallCommandAddedEvent>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseShellCallCommandDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseShellCallCommandDoneEvent>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseShellCallOutputContentDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseShellCallOutputContentDoneEvent>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInProgressEvent>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFailedEvent>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseIncompleteEvent>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemAddedEvent>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputItemDoneEvent>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseReasoningSummaryPartAddedEvent>>(&value)
        {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseReasoningSummaryPartDoneEvent>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseReasoningSummaryTextDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseReasoningSummaryTextDoneEvent>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningTextDeltaEvent>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningTextDoneEvent>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseRefusalDeltaEvent>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseRefusalDoneEvent>>(&value) {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseTextDeltaEvent>>(&value) {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseTextDoneEvent>>(&value) {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseWebSearchCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseWebSearchCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseWebSearchCallSearchingEvent>>(&value)
        {
            return Ok(Self::Alternative43(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseImageGenCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative44(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseImageGenCallGeneratingEvent>>(&value)
        {
            return Ok(Self::Alternative45(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseImageGenCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative46(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseImageGenCallPartialImageEvent>>(&value)
        {
            return Ok(Self::Alternative47(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMcpCallArgumentsDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative48(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMcpCallArgumentsDoneEvent>>(&value)
        {
            return Ok(Self::Alternative49(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMcpCallCompletedEvent>>(&value) {
            return Ok(Self::Alternative50(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMcpCallFailedEvent>>(&value) {
            return Ok(Self::Alternative51(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMcpCallInProgressEvent>>(&value) {
            return Ok(Self::Alternative52(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMcpListToolsCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative53(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMcpListToolsFailedEvent>>(&value) {
            return Ok(Self::Alternative54(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseMcpListToolsInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative55(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseOutputTextAnnotationAddedEvent>>(&value)
        {
            return Ok(Self::Alternative56(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseQueuedEvent>>(&value) {
            return Ok(Self::Alternative57(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallInputDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative58(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallInputDoneEvent>>(&value)
        {
            return Ok(Self::Alternative59(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseUserInputContentUnion {
    Alternative1(Box<GenBetaBetaResponseInputTextContent>),
    Alternative2(Box<GenBetaBetaResponseInputImageContent>),
    Alternative3(Box<GenBetaBetaResponseInputFileContent>),
    Alternative4(Box<GenBetaBetaResponseInputAudioURL>),
    Alternative5(Box<GenBetaBetaResponseInputAudioFile>),
    Alternative6(Box<GenBetaBetaResponseClientVideoReference>),
    Alternative7(Box<GenBetaBetaResponseHostedVideoReference>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseUserInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputTextContent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputImageContent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputFileContent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputAudioURL>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputAudioFile>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClientVideoReference>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseHostedVideoReference>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseWebsocketInputItemUnion {
    Alternative1(Box<GenBetaBetaEasyInputMessage>),
    Alternative2(Box<GenBetaBetaResponseInputItemMessage>),
    Alternative3(Box<GenBetaBetaResponseOutputMessage>),
    Alternative4(Box<GenBetaBetaResponseFileSearchToolCall>),
    Alternative5(Box<GenBetaBetaResponseComputerToolCall>),
    Alternative6(Box<GenBetaBetaResponseInputItemComputerCallOutput>),
    Alternative7(Box<GenBetaBetaResponseFunctionWebSearch>),
    Alternative8(Box<GenBetaBetaResponseFunctionToolCall>),
    Alternative9(Box<GenBetaBetaResponseInputItemFunctionCallOutput>),
    Alternative10(Box<GenBetaBetaResponseInputItemAgentMessage>),
    Alternative11(Box<GenBetaBetaResponseInputItemMultiAgentCall>),
    Alternative12(Box<GenBetaBetaResponseInputItemMultiAgentCallOutput>),
    Alternative13(Box<GenBetaBetaResponseInputItemToolSearchCall>),
    Alternative14(Box<GenBetaBetaResponseToolSearchOutputItemParam>),
    Alternative15(Box<GenBetaBetaResponseInputItemAdditionalTools>),
    Alternative16(Box<GenBetaBetaResponseConfigurationUpdateItemParam>),
    Alternative17(Box<GenBetaBetaResponseReasoningItem>),
    Alternative18(Box<GenBetaBetaResponseReasoningDeadlineParam>),
    Alternative19(Box<GenBetaBetaResponseCurrentTimeReminderParam>),
    Alternative20(Box<GenBetaBetaResponseClockCallParam>),
    Alternative21(Box<GenBetaBetaResponseClockCallOutputParam>),
    Alternative22(Box<GenBetaBetaResponseCompactionItemParam>),
    Alternative23(Box<GenBetaBetaResponseInputItemImageGenerationCall>),
    Alternative24(Box<GenBetaBetaResponseCodeInterpreterToolCall>),
    Alternative25(Box<GenBetaBetaResponseInputItemLocalShellCall>),
    Alternative26(Box<GenBetaBetaResponseInputItemLocalShellCallOutput>),
    Alternative27(Box<GenBetaBetaResponseInputItemShellCall>),
    Alternative28(Box<GenBetaBetaResponseInputItemShellCallOutput>),
    Alternative29(Box<GenBetaBetaResponseInputItemApplyPatchCall>),
    Alternative30(Box<GenBetaBetaResponseInputItemApplyPatchCallOutput>),
    Alternative31(Box<GenBetaBetaResponseInputItemMcpListTools>),
    Alternative32(Box<GenBetaBetaResponseInputItemMcpApprovalRequest>),
    Alternative33(Box<GenBetaBetaResponseInputItemMcpApprovalResponse>),
    Alternative34(Box<GenBetaBetaResponseInputItemMcpCall>),
    Alternative35(Box<GenBetaBetaResponseCustomToolCallOutput>),
    Alternative36(Box<GenBetaBetaResponseCustomToolCall>),
    Alternative37(Box<GenBetaBetaResponseInputItemCompactionTrigger>),
    Alternative38(Box<GenBetaBetaResponseInputItemItemReference>),
    Alternative39(Box<GenBetaBetaResponseInputItemProgram>),
    Alternative40(Box<GenBetaBetaResponseInputItemProgramOutput>),
    Alternative41(Box<GenBetaBetaResponseMediaUserMessage>),
    Alternative42(Box<GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParam>),
    Alternative43(Box<GenBetaBetaResponseVideoMetadataCallInput>),
    Alternative44(Box<GenBetaBetaResponseVideoReadCallInput>),
    Alternative45(Box<GenBetaBetaResponseVideoMetadataCallOutputInput>),
    Alternative46(Box<GenBetaBetaResponseVideoReadCallOutputInput>),
    Alternative47(Box<GenBetaBetaResponseWebsocketUserMessage>),
    Alternative48(
        Box<GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParam>,
    ),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseWebsocketInputItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaEasyInputMessage>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemMessage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputMessage>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseComputerToolCall>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemComputerCallOutput>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionWebSearch>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCall>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemFunctionCallOutput>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemAgentMessage>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemMultiAgentCall>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemMultiAgentCallOutput>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemToolSearchCall>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseToolSearchOutputItemParam>>(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemAdditionalTools>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseConfigurationUpdateItemParam>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningItem>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningDeadlineParam>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCurrentTimeReminderParam>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCallParam>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCallOutputParam>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCompactionItemParam>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemImageGenerationCall>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemLocalShellCall>>(&value) {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemLocalShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemShellCall>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemShellCallOutput>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemApplyPatchCall>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemApplyPatchCallOutput>>(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemMcpListTools>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemMcpApprovalRequest>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputItemMcpApprovalResponse>>(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemMcpCall>>(&value) {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutput>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCall>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemCompactionTrigger>>(&value)
        {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemItemReference>>(&value) {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemProgram>>(&value) {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputItemProgramOutput>>(&value) {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseMediaUserMessage>>(&value) {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParam>,
        >(&value)
        {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoMetadataCallInput>>(&value) {
            return Ok(Self::Alternative43(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadCallInput>>(&value) {
            return Ok(Self::Alternative44(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseVideoMetadataCallOutputInput>>(&value)
        {
            return Ok(Self::Alternative45(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadCallOutputInput>>(&value) {
            return Ok(Self::Alternative46(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseWebsocketUserMessage>>(&value) {
            return Ok(Self::Alternative47(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParam>,
        >(&value)
        {
            return Ok(Self::Alternative48(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponsesClientEventUnion {
    Alternative1(Box<GenBetaBetaResponsesClientEventResponseCreate>),
    Alternative2(Box<GenBetaBetaResponseSteerEvent>),
    Alternative3(Box<GenBetaBetaResponseInjectEvent>),
    Alternative4(Box<GenBetaBetaResponseContentPartBufferCreateEvent>),
    Alternative5(Box<GenBetaBetaResponseContentPartBufferAppendEvent>),
    Alternative6(Box<GenBetaBetaResponseContentPartBufferDeleteEvent>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponsesClientEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponsesClientEventResponseCreate>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseSteerEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInjectEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartBufferCreateEvent>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartBufferAppendEvent>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartBufferDeleteEvent>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponsesServerEventUnion {
    Alternative1(Box<GenBetaBetaResponsesServerEventBetaResponseAudioWsDelta>),
    Alternative2(Box<GenBetaBetaResponsesServerEventBetaResponseAudioWsDone>),
    Alternative3(Box<GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDelta>),
    Alternative4(Box<GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDone>),
    Alternative5(Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDelta>),
    Alternative6(Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDone>),
    Alternative7(Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompleted>),
    Alternative8(Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgress>),
    Alternative9(Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpreting>),
    Alternative10(Box<GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompacting>),
    Alternative11(Box<GenBetaBetaResponsesServerEventBetaResponseWsCompleted>),
    Alternative12(Box<GenBetaBetaResponsesServerEventBetaResponseContentPartWsAdded>),
    Alternative13(Box<GenBetaBetaResponsesServerEventBetaResponseContentPartWsDone>),
    Alternative14(Box<GenBetaBetaResponsesServerEventBetaResponseWsCreated>),
    Alternative15(Box<GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompleted>),
    Alternative16(Box<GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgress>),
    Alternative17(Box<GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearching>),
    Alternative18(Box<GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDelta>),
    Alternative19(Box<GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDone>),
    Alternative20(Box<GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAdded>),
    Alternative21(Box<GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDelta>),
    Alternative22(Box<GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDone>),
    Alternative23(Box<GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDelta>),
    Alternative24(Box<GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDone>),
    Alternative25(Box<GenBetaBetaResponsesServerEventBetaResponseInWsProgress>),
    Alternative26(Box<GenBetaBetaResponsesServerEventBetaResponseWsFailed>),
    Alternative27(Box<GenBetaBetaResponsesServerEventBetaResponseWsIncomplete>),
    Alternative28(Box<GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAdded>),
    Alternative29(Box<GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDone>),
    Alternative30(Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAdded>),
    Alternative31(Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDone>),
    Alternative32(Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDelta>),
    Alternative33(Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDone>),
    Alternative34(Box<GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDelta>),
    Alternative35(Box<GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDone>),
    Alternative36(Box<GenBetaBetaResponsesServerEventBetaResponseRefusalWsDelta>),
    Alternative37(Box<GenBetaBetaResponsesServerEventBetaResponseRefusalWsDone>),
    Alternative38(Box<GenBetaBetaResponsesServerEventBetaResponseTextWsDelta>),
    Alternative39(Box<GenBetaBetaResponsesServerEventBetaResponseTextWsDone>),
    Alternative40(Box<GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompleted>),
    Alternative41(Box<GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgress>),
    Alternative42(Box<GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearching>),
    Alternative43(Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompleted>),
    Alternative44(Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGenerating>),
    Alternative45(Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgress>),
    Alternative46(Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImage>),
    Alternative47(Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDelta>),
    Alternative48(Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDone>),
    Alternative49(Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompleted>),
    Alternative50(Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailed>),
    Alternative51(Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgress>),
    Alternative52(Box<GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompleted>),
    Alternative53(Box<GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailed>),
    Alternative54(Box<GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgress>),
    Alternative55(Box<GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAdded>),
    Alternative56(Box<GenBetaBetaResponsesServerEventBetaResponseWsQueued>),
    Alternative57(Box<GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDelta>),
    Alternative58(Box<GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDone>),
    Alternative59(Box<GenBetaBetaResponsesServerEventBetaResponseWsError>),
    Alternative60(Box<GenBetaBetaResponseSteerAcceptedEvent>),
    Alternative61(Box<GenBetaBetaResponseSteerPendingEvent>),
    Alternative62(Box<GenBetaBetaResponseSteerFailedEvent>),
    Alternative63(Box<GenBetaBetaResponseInjectCreatedEvent>),
    Alternative64(Box<GenBetaBetaResponseInjectFailedEvent>),
    Alternative65(Box<GenBetaBetaResponseContentPartBufferCreatedEvent>),
    Alternative66(Box<GenBetaBetaResponseContentPartBufferAppendedEvent>),
    Alternative67(Box<GenBetaBetaResponseContentPartBufferDeletedEvent>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponsesServerEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseAudioWsDelta>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseAudioWsDone>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpreting>,
        >(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompacting>,
        >(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseWsCompleted>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseContentPartWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseContentPartWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseWsCreated>>(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearching>,
        >(&value)
        {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseInWsProgress>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseWsFailed>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseWsIncomplete>>(&value)
        {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseRefusalWsDelta>>(&value)
        {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseRefusalWsDone>>(&value)
        {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseTextWsDelta>>(&value)
        {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseTextWsDone>>(&value)
        {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearching>,
        >(&value)
        {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative43(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGenerating>,
        >(&value)
        {
            return Ok(Self::Alternative44(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative45(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImage>,
        >(&value)
        {
            return Ok(Self::Alternative46(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative47(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative48(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative49(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailed>>(&value)
        {
            return Ok(Self::Alternative50(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative51(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative52(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailed>,
        >(&value)
        {
            return Ok(Self::Alternative53(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative54(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative55(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseWsQueued>>(&value)
        {
            return Ok(Self::Alternative56(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative57(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative58(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponsesServerEventBetaResponseWsError>>(&value)
        {
            return Ok(Self::Alternative59(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseSteerAcceptedEvent>>(&value) {
            return Ok(Self::Alternative60(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseSteerPendingEvent>>(&value) {
            return Ok(Self::Alternative61(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseSteerFailedEvent>>(&value) {
            return Ok(Self::Alternative62(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInjectCreatedEvent>>(&value) {
            return Ok(Self::Alternative63(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInjectFailedEvent>>(&value) {
            return Ok(Self::Alternative64(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartBufferCreatedEvent>>(&value)
        {
            return Ok(Self::Alternative65(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartBufferAppendedEvent>>(&value)
        {
            return Ok(Self::Alternative66(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartBufferDeletedEvent>>(&value)
        {
            return Ok(Self::Alternative67(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaToolDefinitionUnion {
    Alternative1(Box<GenBetaBetaToolDefinitionFunction>),
    Alternative2(Box<GenBetaBetaFileSearchTool>),
    Alternative3(Box<GenBetaBetaComputerTool>),
    Alternative4(Box<GenBetaBetaComputerUsePreviewTool>),
    Alternative5(Box<GenBetaBetaWebSearchTool>),
    Alternative6(Box<GenBetaBetaToolDefinitionMcp>),
    Alternative7(Box<GenBetaBetaToolDefinitionCodeInterpreter>),
    Alternative8(Box<GenBetaBetaClockTool>),
    Alternative9(Box<GenBetaBetaToolDefinitionProgrammaticToolCalling>),
    Alternative10(Box<GenBetaBetaToolDefinitionImageGeneration>),
    Alternative11(Box<GenBetaBetaFunctionShellTool>),
    Alternative12(Box<GenBetaBetaCustomTool>),
    Alternative13(Box<GenBetaBetaNamespaceTool>),
    Alternative14(Box<GenBetaBetaToolSearchTool>),
    Alternative15(Box<GenBetaBetaWebSearchPreviewTool>),
    Alternative16(Box<GenBetaBetaApplyPatchTool>),
    Alternative17(Box<GenBetaBetaResponseVideoReadTool>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaToolDefinitionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolDefinitionFunction>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFileSearchTool>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerTool>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerUsePreviewTool>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaWebSearchTool>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolDefinitionMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolDefinitionCodeInterpreter>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaClockTool>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaToolDefinitionProgrammaticToolCalling>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolDefinitionImageGeneration>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFunctionShellTool>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaCustomTool>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaNamespaceTool>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolSearchTool>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaWebSearchPreviewTool>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaApplyPatchTool>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadTool>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaToolReferenceUnion {
    Alternative1(Box<GenBetaBetaFunctionToolReference>),
    Alternative2(Box<GenBetaBetaCustomToolReference>),
    Alternative3(Box<GenBetaBetaNamespaceToolReference>),
    Alternative4(Box<GenBetaBetaMcpToolReference>),
    Alternative5(Box<GenBetaBetaHostedToolReference>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaToolReferenceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFunctionToolReference>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaCustomToolReference>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaNamespaceToolReference>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaMcpToolReference>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaHostedToolReference>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaToolUnion {
    Alternative1(Box<GenBetaBetaFunctionTool>),
    Alternative2(Box<GenBetaBetaFileSearchTool>),
    Alternative3(Box<GenBetaBetaComputerTool>),
    Alternative4(Box<GenBetaBetaComputerUsePreviewTool>),
    Alternative5(Box<GenBetaBetaWebSearchTool>),
    Alternative6(Box<GenBetaBetaToolMcp>),
    Alternative7(Box<GenBetaBetaToolCodeInterpreter>),
    Alternative8(Box<GenBetaBetaClockTool>),
    Alternative9(Box<GenBetaBetaToolProgrammaticToolCalling>),
    Alternative10(Box<GenBetaBetaToolImageGeneration>),
    Alternative11(Box<GenBetaBetaToolLocalShell>),
    Alternative12(Box<GenBetaBetaFunctionShellTool>),
    Alternative13(Box<GenBetaBetaCustomTool>),
    Alternative14(Box<GenBetaBetaNamespaceTool>),
    Alternative15(Box<GenBetaBetaToolSearchTool>),
    Alternative16(Box<GenBetaBetaWebSearchPreviewTool>),
    Alternative17(Box<GenBetaBetaApplyPatchTool>),
    Alternative18(Box<GenBetaBetaResponseVideoReadTool>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaToolUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFunctionTool>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFileSearchTool>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerTool>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerUsePreviewTool>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaWebSearchTool>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolCodeInterpreter>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaClockTool>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolProgrammaticToolCalling>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolImageGeneration>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolLocalShell>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFunctionShellTool>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaCustomTool>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaNamespaceTool>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolSearchTool>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaWebSearchPreviewTool>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaApplyPatchTool>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadTool>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaToolUpdateEntryUnion {
    Alternative1(Box<GenBetaBetaToolDefinitionEntry>),
    Alternative2(Box<GenBetaBetaToolReferenceEntry>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaToolUpdateEntryUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolDefinitionEntry>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolReferenceEntry>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaToolUpdateUnion {
    Alternative1(Box<GenBetaBetaReplaceToolUpdate>),
    Alternative2(Box<GenBetaBetaIncrementalToolUpdate>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaToolUpdateUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaReplaceToolUpdate>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaIncrementalToolUpdate>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaEnvironmentParamUnion {
    Alternative1(Box<GenBetaEnvironmentParamEnvironmentParamNone>),
    Alternative2(Box<GenBetaEnvironmentParamEnvironmentParamOpenAIHosted>),
    Alternative3(Box<GenBetaEnvironmentParamEnvironmentParamSelfHosted>),
}

impl<'de> Deserialize<'de> for PublicBetaEnvironmentParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaEnvironmentParamEnvironmentParamNone>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaEnvironmentParamEnvironmentParamOpenAIHosted>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaEnvironmentParamEnvironmentParamSelfHosted>>(&value)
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
pub enum PublicBetaEnvironmentUnion {
    Alternative1(Box<GenBetaEnvironmentEnvironmentResourceNone>),
    Alternative2(Box<GenBetaEnvironmentEnvironmentResourceOpenAIHosted>),
    Alternative3(Box<GenBetaEnvironmentEnvironmentResourceSelfHosted>),
}

impl<'de> Deserialize<'de> for PublicBetaEnvironmentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaEnvironmentEnvironmentResourceNone>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaEnvironmentEnvironmentResourceOpenAIHosted>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaEnvironmentEnvironmentResourceSelfHosted>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaApplyPatchTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaApplyPatchToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaApplyPatchToolAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaClockTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaClockToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerUsePreviewTool {
    #[serde(rename = "display_height")]
    pub displayHeight: i64,
    #[serde(rename = "display_width")]
    pub displayWidth: i64,
    pub environment: GenBetaBetaComputerUsePreviewToolEnvironmentLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerUsePreviewToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaCustomTool {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaCustomToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaCustomToolAllowedCallersItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaCustomToolReference {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaCustomToolReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaEasyInputMessage {
    pub content: Value,
    pub role: GenBetaBetaEasyInputMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenBetaBetaEasyInputMessagePhaseLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenBetaBetaEasyInputMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFileSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFileSearchToolTypeLiteral,
    #[serde(rename = "vector_store_ids")]
    pub vectorStoreIds: Vec<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_num_results"
    )]
    pub maxNumResults: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ranking_options"
    )]
    pub rankingOptions: Optional<Box<GenBetaBetaFileSearchToolRankingOptions>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFileSearchToolRankingOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "hybrid_search"
    )]
    pub hybridSearch: Optional<Box<GenBetaBetaFileSearchToolRankingOptionsHybridSearch>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ranker: Optional<GenBetaBetaFileSearchToolRankingOptionsRankerLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "score_threshold"
    )]
    pub scoreThreshold: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFileSearchToolRankingOptionsHybridSearch {
    #[serde(rename = "embedding_weight")]
    pub embeddingWeight: f64,
    #[serde(rename = "text_weight")]
    pub textWeight: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFunctionShellTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFunctionShellToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaFunctionShellToolAllowedCallersItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFunctionTool {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFunctionToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaFunctionToolAllowedCallersItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_schema"
    )]
    pub outputSchema: Optional<BTreeMap<String, Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFunctionToolReference {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFunctionToolReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaHostedToolReference {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaHostedToolReferenceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaIncrementalToolUpdate {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub add: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub remove: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaMcpToolReference {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaMcpToolReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaNamespaceTool {
    pub description: String,
    pub name: String,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaNamespaceToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaNamespaceToolReference {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaNamespaceToolReferenceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaReplaceToolUpdate {
    pub replace: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "access_programs"
    )]
    pub accessPrograms: Optional<Box<GenBetaBetaResponseAccessPrograms>>,
    #[serde(rename = "created_at")]
    pub createdAt: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaBetaResponseError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "incomplete_details"
    )]
    pub incompleteDetails: Optional<Box<GenBetaBetaResponseIncompleteDetails>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<GenBetaBetaResponseInstructionsUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: String,
    pub object: GenBetaBetaResponseObjectLiteral,
    pub output: Vec<Value>,
    #[serde(rename = "parallel_tool_calls")]
    pub parallelToolCalls: bool,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(rename = "tool_choice")]
    pub toolChoice: Value,
    pub tools: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completed_at"
    )]
    pub completedAt: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<Box<GenBetaBetaResponseConversation>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub image: Optional<Box<GenBetaBetaResponseImage>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_transformations"
    )]
    pub inputTransformations: Optional<Vec<Box<GenBetaBetaResponseInputTransformation>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_tool_calls"
    )]
    pub maxToolCalls: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Box<GenBetaBetaResponseModeration>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_response_id"
    )]
    pub previousResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Box<GenBetaBetaResponsePrompt>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_diagnostics"
    )]
    pub promptCacheDiagnostics: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_key"
    )]
    pub promptCacheKey: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions: Optional<Box<GenBetaBetaResponsePromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention: Optional<GenBetaBetaResponsePromptCacheRetentionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaBetaResponseReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<Option<GenBetaBetaResponseServiceTierValueLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaBetaResponseTextConfig>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_usage"
    )]
    pub toolUsage: Optional<Box<GenBetaBetaResponseToolUsage>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "top_logprobs"
    )]
    pub topLogprobs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<GenBetaBetaResponseTruncationLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaBetaResponseUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAccessPrograms {
    pub cyber: GenBetaBetaResponseAccessProgramsCyberLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub operation: Value,
    pub status: GenBetaBetaResponseApplyPatchToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseApplyPatchToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseApplyPatchToolCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseApplyPatchToolCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioDeltaEvent {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseAudioDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioDoneEvent {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseAudioDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioTranscriptDeltaEvent {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseAudioTranscriptDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioTranscriptDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioTranscriptDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioTranscriptDoneEvent {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseAudioTranscriptDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioTranscriptDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAudioTranscriptDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClientVideoReference {
    pub execution: GenBetaBetaResponseClientVideoReferenceExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseClientVideoReferenceTypeLiteral,
    #[serde(rename = "video_id")]
    pub videoId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseClientVideoReferencePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClientVideoReferencePromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClockCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseClockCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseClockCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClockCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClockCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseClockCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseClockCallOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClockCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClockCallOutputParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseClockCallOutputParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseClockCallParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseClockCallParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallCodeDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallCodeDoneEvent {
    pub code: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCodeInterpreterCallCodeDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallCodeDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallCodeDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCodeInterpreterCallCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallCompletedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallCompletedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCodeInterpreterCallInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallInProgressEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallInProgressEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallInterpretingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCodeInterpreterCallInterpretingEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallInterpretingEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterCallInterpretingEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterToolCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub outputs: Optional<Vec<Value>>,
    pub status: GenBetaBetaResponseCodeInterpreterToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCodeInterpreterToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterToolCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCodeInterpreterToolCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompactionCompactingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCompactionCompactingEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCompactionCompactingEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompactionCompactingEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompactionItem {
    pub id: String,
    #[serde(rename = "encrypted_content")]
    pub encryptedContent: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCompactionItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCompactionItemAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompactionItemAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompactionItemParam {
    #[serde(rename = "encrypted_content")]
    pub encryptedContent: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCompactionItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCompactionItemParamAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompactionItemParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompletedEvent {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCompletedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCompletedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseComputerToolCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "pending_safety_checks")]
    pub pendingSafetyChecks: Vec<Box<GenBetaBetaResponseComputerToolCallPendingSafetyCheck>>,
    pub status: GenBetaBetaResponseComputerToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseComputerToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub actions: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseComputerToolCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseComputerToolCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseComputerToolCallOutputItem {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Box<GenBetaBetaResponseComputerToolCallOutputScreenshot>,
    pub status: GenBetaBetaResponseComputerToolCallOutputItemStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseComputerToolCallOutputItemTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledged_safety_checks"
    )]
    pub acknowledgedSafetyChecks:
        Optional<Vec<Box<GenBetaBetaResponseComputerToolCallOutputItemAcknowledgedSafetyCheck>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseComputerToolCallOutputItemAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseComputerToolCallOutputItemAcknowledgedSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseComputerToolCallOutputItemAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseComputerToolCallOutputScreenshot {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseComputerToolCallOutputScreenshotTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseComputerToolCallPendingSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItem {
    pub id: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseConfigurationUpdateItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseConfigurationUpdateItemAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaBetaResponseConfigurationUpdateItemReasoning>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaBetaResponseConfigurationUpdateItemText>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseConfigurationUpdateItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseConfigurationUpdateItemParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaBetaResponseConfigurationUpdateItemParamReasoning>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaBetaResponseConfigurationUpdateItemParamText>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaBetaResponseConfigurationUpdateItemParamReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental:
        Optional<Box<GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimental {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub persistent: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamText {
    pub format: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaBetaResponseConfigurationUpdateItemReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental:
        Optional<Box<GenBetaBetaResponseConfigurationUpdateItemReasoningExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemReasoningExperimental {
    pub persistent: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemText {
    pub format: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartAddedEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Value,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContentPartAddedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartAddedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartBufferAppendEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    pub data: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferAppendEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartBufferAppendedEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferAppendedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartBufferAudio {
    pub format: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferAudioTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartBufferCreateEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    pub content: Box<GenBetaBetaResponseContentPartBufferAudio>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferCreateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartBufferCreatedEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    pub content: Box<GenBetaBetaResponseContentPartBufferAudio>,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferCreatedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartBufferDeleteEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferDeleteEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartBufferDeletedEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferDeletedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Value,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContentPartDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseContentPartDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConversation {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCreatedEvent {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCreatedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCreatedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCreatedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCurrentTimeReminder {
    pub id: String,
    #[serde(rename = "current_time")]
    pub currentTime: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCurrentTimeReminderTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCurrentTimeReminderAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCurrentTimeReminderAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCurrentTimeReminderParam {
    pub id: String,
    #[serde(rename = "current_time")]
    pub currentTime: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCurrentTimeReminderParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCall {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub input: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallInputDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallInputDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallInputDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallInputDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallInputDoneEvent {
    pub input: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallInputDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallInputDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallInputDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: GenBetaBetaResponseCustomToolCallOutputOutputUnion,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallOutputItem {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: GenBetaBetaResponseCustomToolCallOutputItemOutputUnion,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallOutputItemTypeLiteral,
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    pub status: GenBetaBetaResponseCustomToolCallOutputItemStatusLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseError {
    pub code: GenBetaBetaResponseErrorCodeLiteral,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub misalignment: Optional<Box<GenBetaBetaResponseErrorMisalignment>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseErrorEvent {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseErrorEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseErrorEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseErrorEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseErrorMisalignment {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "detailed_explanation"
    )]
    pub detailedExplanation: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "error_type"
    )]
    pub errorType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "review_target"
    )]
    pub reviewTarget: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub steer: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFailedEvent {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFailedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFailedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFailedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFileSearchCallCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchCallCompletedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchCallCompletedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFileSearchCallInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchCallInProgressEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchCallInProgressEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchCallSearchingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFileSearchCallSearchingEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchCallSearchingEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchCallSearchingEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchToolCall {
    pub id: String,
    pub queries: Vec<String>,
    pub status: GenBetaBetaResponseFileSearchToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFileSearchToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Box<GenBetaBetaResponseFileSearchToolCallResult>>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchToolCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFileSearchToolCallResult {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<BTreeMap<String, Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filename: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub score: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionCallArgumentsDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionCallArgumentsDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionCallArgumentsDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionCallArgumentsDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionCallArgumentsDoneEvent {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionCallArgumentsDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionCallArgumentsDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionCallArgumentsDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellCallOutputContent {
    pub outcome: Value,
    pub stderr: String,
    pub stdout: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCall {
    pub id: String,
    pub action: Box<GenBetaBetaResponseFunctionShellToolCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Option<Value>>,
    pub status: GenBetaBetaResponseFunctionShellToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionShellToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCallAction {
    pub commands: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "timeout_ms"
    )]
    pub timeoutMs: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    pub output: Vec<Box<GenBetaBetaResponseFunctionShellToolCallOutputOutput>>,
    pub status: GenBetaBetaResponseFunctionShellToolCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellToolCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionShellToolCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCallOutputOutput {
    pub outcome: Value,
    pub stderr: String,
    pub stdout: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionToolCall {
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseFunctionToolCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionToolCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionToolCallOutputItem {
    pub id: String,
    pub output: GenBetaBetaResponseFunctionToolCallOutputItemOutputUnion,
    pub status: GenBetaBetaResponseFunctionToolCallOutputItemStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallOutputItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionToolCallOutputItemAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionToolCallOutputItemAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionWebSearch {
    pub id: String,
    pub action: Value,
    pub status: GenBetaBetaResponseFunctionWebSearchStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionWebSearchTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionWebSearchAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionWebSearchAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseHostedVideoReference {
    pub execution: GenBetaBetaResponseHostedVideoReferenceExecutionLiteral,
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseHostedVideoReferenceTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImage {
    #[serde(rename = "context_compression")]
    pub contextCompression: GenBetaBetaResponseImageContextCompressionLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseImageGenCallCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallCompletedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallCompletedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallGeneratingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseImageGenCallGeneratingEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallGeneratingEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallGeneratingEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseImageGenCallInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallInProgressEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallInProgressEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallPartialImageEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "partial_image_b64")]
    pub partialImageB64: String,
    #[serde(rename = "partial_image_index")]
    pub partialImageIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseImageGenCallPartialImageEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallPartialImageEventAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImageGenCallPartialImageEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInProgressEvent {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInProgressEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInProgressEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseIncompleteDetails {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<GenBetaBetaResponseIncompleteDetailsReasonLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseIncompleteEvent {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseIncompleteEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseIncompleteEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseIncompleteEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInjectCreatedEvent {
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInjectCreatedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInjectEvent {
    pub input: Vec<Value>,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInjectEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInjectFailedEvent {
    pub error: Box<GenBetaBetaResponseInjectFailedEventError>,
    pub input: Vec<Value>,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInjectFailedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInjectFailedEventError {
    pub code: GenBetaBetaResponseInjectFailedEventErrorCodeLiteral,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputAudioFile {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputAudioFileTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseInputAudioFilePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputAudioFilePromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputAudioFilePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputAudioFilePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputAudioURL {
    #[serde(rename = "audio_url")]
    pub audioUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputAudioURLTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenBetaBetaResponseInputAudioUrlPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputAudioUrlPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputFile {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputFileTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenBetaBetaResponseInputFileDetailLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_data"
    )]
    pub fileData: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_url"
    )]
    pub fileUrl: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filename: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenBetaBetaResponseInputFilePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputFileContent {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputFileContentTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenBetaBetaResponseInputFileContentDetailLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_data"
    )]
    pub fileData: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_url"
    )]
    pub fileUrl: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filename: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseInputFileContentPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputFileContentPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputFileContentPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputFileContentPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputFilePromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputFilePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputFilePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputImage {
    pub detail: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputImageTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenBetaBetaResponseInputImagePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputImageContent {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputImageContentTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseInputImageContentPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputImageContentPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputImageContentPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputImageContentPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputImagePromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputImagePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputImagePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemAdditionalTools {
    pub role: GenBetaBetaResponseInputItemAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemAdditionalToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemAdditionalToolsAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemAdditionalToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemAgentMessage {
    pub author: String,
    pub content: Vec<Value>,
    pub recipient: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemAgentMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemAgentMessageAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemAgentMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemApplyPatchCall {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub operation: Value,
    pub status: GenBetaBetaResponseInputItemApplyPatchCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemApplyPatchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemApplyPatchCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemApplyPatchCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemApplyPatchCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseInputItemApplyPatchCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemApplyPatchCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemApplyPatchCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemApplyPatchCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParam {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent:
        Optional<Box<GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<
        GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral,
    >,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemCompactionTrigger {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemCompactionTriggerTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemCompactionTriggerAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemCompactionTriggerAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemComputerCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Box<GenBetaBetaResponseComputerToolCallOutputScreenshot>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemComputerCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledged_safety_checks"
    )]
    pub acknowledgedSafetyChecks:
        Optional<Vec<Box<GenBetaBetaResponseInputItemComputerCallOutputAcknowledgedSafetyCheck>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemComputerCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemComputerCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemComputerCallOutputAcknowledgedSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemComputerCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemFunctionCallOutput {
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemFunctionCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemFunctionCallOutputAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemFunctionCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemFunctionCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemImageGenerationCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub result: Optional<String>,
    pub status: GenBetaBetaResponseInputItemImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenBetaBetaResponseInputItemImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemImageGenerationCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenBetaBetaResponseInputItemImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaBetaResponseInputItemImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenBetaBetaResponseInputItemImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenBetaBetaResponseInputItemImageGenerationCallQualityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "revised_prompt"
    )]
    pub revisedPrompt: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "svg_usage"
    )]
    pub svgUsage: Optional<Box<GenBetaBetaResponseInputItemImageGenerationCallSvgUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemImageGenerationCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemImageGenerationCallError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "moderation_details"
    )]
    pub moderationDetails:
        Optional<Box<GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage:
        GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemImageGenerationCallSvgUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    pub model: String,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemItemReference {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemItemReferenceAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenBetaBetaResponseInputItemItemReferenceTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemItemReferenceAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemLocalShellCall {
    pub id: String,
    pub action: Box<GenBetaBetaResponseInputItemLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseInputItemLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemLocalShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemLocalShellCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemLocalShellCallActionTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "timeout_ms"
    )]
    pub timeoutMs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "working_directory"
    )]
    pub workingDirectory: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemLocalShellCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemLocalShellCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemLocalShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemLocalShellCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemMcpApprovalRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemMcpApprovalRequestAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpApprovalRequestAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpApprovalResponse {
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemMcpApprovalResponseAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpApprovalResponseAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemMcpCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemMcpCallAgent>>,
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
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemMcpCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenBetaBetaResponseInputItemMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemMcpListToolsAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpListToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMcpListToolsTool {
    #[serde(rename = "input_schema")]
    pub inputSchema: Value,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotations: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMessage {
    pub content: Vec<Value>,
    pub role: GenBetaBetaResponseInputItemMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemMessageAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemMessageStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenBetaBetaResponseInputItemMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMultiAgentCall {
    pub action: GenBetaBetaResponseInputItemMultiAgentCallActionLiteral,
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemMultiAgentCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemMultiAgentCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMultiAgentCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMultiAgentCallOutput {
    pub action: GenBetaBetaResponseInputItemMultiAgentCallOutputActionLiteral,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenBetaBetaResponseInputItemMultiAgentCallOutputOutput>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemMultiAgentCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemMultiAgentCallOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMultiAgentCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemMultiAgentCallOutputOutput {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemMultiAgentCallOutputOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotations: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemProgramTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemProgramAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemProgramAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenBetaBetaResponseInputItemProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemProgramOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemProgramOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemProgramOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemShellCall {
    pub action: Box<GenBetaBetaResponseInputItemShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemShellCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemShellCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemShellCallAction {
    pub commands: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "timeout_ms"
    )]
    pub timeoutMs: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemShellCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemShellCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenBetaBetaResponseFunctionShellCallOutputContent>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemShellCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemShellCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemToolSearchCall {
    pub arguments: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputItemToolSearchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputItemToolSearchCallAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenBetaBetaResponseInputItemToolSearchCallExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputItemToolSearchCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputItemToolSearchCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputTextTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenBetaBetaResponseInputTextPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputTextContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputTextContentTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseInputTextContentPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputTextContentPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputTextContentPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputTextContentPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputTextPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputTextPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseInputTextPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputTransformation {
    pub id: String,
    pub action: GenBetaBetaResponseInputTransformationActionLiteral,
    pub reason: GenBetaBetaResponseInputTransformationReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputTransformationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallArgumentsDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpCallArgumentsDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallArgumentsDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallArgumentsDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallArgumentsDoneEvent {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpCallArgumentsDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallArgumentsDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallArgumentsDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpCallCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallCompletedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallCompletedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallFailedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpCallFailedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallFailedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallFailedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpCallInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallInProgressEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpCallInProgressEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpListToolsCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpListToolsCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpListToolsCompletedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpListToolsCompletedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpListToolsFailedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpListToolsFailedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpListToolsFailedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpListToolsFailedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpListToolsInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseMcpListToolsInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpListToolsInProgressEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMcpListToolsInProgressEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseMediaUserMessage {
    pub content: Vec<Value>,
    pub role: GenBetaBetaResponseMediaUserMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenBetaBetaResponseMediaUserMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseModeration {
    pub input: Value,
    pub output: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemAddedEvent {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemAddedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemAddedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemAdditionalTools {
    pub id: String,
    pub role: GenBetaBetaResponseOutputItemAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemAdditionalToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemAdditionalToolsAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemAdditionalToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemAgentMessage {
    pub id: String,
    pub author: String,
    pub content: Vec<Value>,
    pub recipient: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemAgentMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemAgentMessageAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemAgentMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemDoneEvent {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemImageGenerationCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub result: Optional<String>,
    pub status: GenBetaBetaResponseOutputItemImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenBetaBetaResponseOutputItemImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemImageGenerationCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenBetaBetaResponseOutputItemImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaBetaResponseOutputItemImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenBetaBetaResponseOutputItemImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenBetaBetaResponseOutputItemImageGenerationCallQualityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "revised_prompt"
    )]
    pub revisedPrompt: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "svg_usage"
    )]
    pub svgUsage: Optional<Box<GenBetaBetaResponseOutputItemImageGenerationCallSvgUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemImageGenerationCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemImageGenerationCallError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "moderation_details"
    )]
    pub moderationDetails:
        Optional<Box<GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage: GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemImageGenerationCallSvgUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    pub model: String,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemLocalShellCall {
    pub id: String,
    pub action: Box<GenBetaBetaResponseOutputItemLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseOutputItemLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemLocalShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemLocalShellCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemLocalShellCallActionTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "timeout_ms"
    )]
    pub timeoutMs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "working_directory"
    )]
    pub workingDirectory: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemLocalShellCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemLocalShellCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseOutputItemLocalShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemLocalShellCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemMcpApprovalRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemMcpApprovalRequestAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpApprovalRequestAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpApprovalResponse {
    pub id: String,
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemMcpApprovalResponseAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpApprovalResponseAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemMcpCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemMcpCallAgent>>,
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
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseOutputItemMcpCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenBetaBetaResponseOutputItemMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemMcpListToolsAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpListToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMcpListToolsTool {
    #[serde(rename = "input_schema")]
    pub inputSchema: Value,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotations: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMultiAgentCall {
    pub id: String,
    pub action: GenBetaBetaResponseOutputItemMultiAgentCallActionLiteral,
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemMultiAgentCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemMultiAgentCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMultiAgentCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMultiAgentCallOutput {
    pub id: String,
    pub action: GenBetaBetaResponseOutputItemMultiAgentCallOutputActionLiteral,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenBetaBetaResponseOutputText>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemMultiAgentCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemMultiAgentCallOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemMultiAgentCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemProgramTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemProgramAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemProgramAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenBetaBetaResponseOutputItemProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputItemProgramOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemProgramOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputItemProgramOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputMessage {
    pub id: String,
    pub content: Vec<Value>,
    pub role: GenBetaBetaResponseOutputMessageRoleLiteral,
    pub status: GenBetaBetaResponseOutputMessageStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputMessageAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenBetaBetaResponseOutputMessagePhaseLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputRefusal {
    pub refusal: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputRefusalTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputText {
    pub annotations: Vec<Value>,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputTextTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputTextAnnotationAddedEvent {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotation:
        Optional<Option<GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationValueUnion>>,
    #[serde(rename = "annotation_index")]
    pub annotationIndex: i64,
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputTextAnnotationAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputTextAnnotationAddedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation {
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "end_index")]
    pub endIndex: i64,
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub filename: String,
    #[serde(rename = "start_index")]
    pub startIndex: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitation {
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub filename: String,
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePath {
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitation {
    #[serde(rename = "end_index")]
    pub endIndex: i64,
    #[serde(rename = "start_index")]
    pub startIndex: i64,
    pub title: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral,
    pub url: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsePrompt {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub variables: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsePromptCacheOptions {
    pub mode: GenBetaBetaResponsePromptCacheOptionsModeLiteral,
    pub ttl: GenBetaBetaResponsePromptCacheOptionsTtlLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "comparison_response_id"
    )]
    pub comparisonResponseId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseQueuedEvent {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseQueuedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseQueuedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseQueuedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenBetaBetaResponseReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaBetaResponseReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental: Optional<Box<GenBetaBetaResponseReasoningExperimental>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "generate_summary"
    )]
    pub generateSummary: Optional<GenBetaBetaResponseReasoningGenerateSummaryLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenBetaBetaResponseReasoningSummaryLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningDeadline {
    pub id: String,
    pub deadline: String,
    pub reason: GenBetaBetaResponseReasoningDeadlineReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningDeadlineTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningDeadlineAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningDeadlineAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningDeadlineParam {
    pub id: String,
    pub deadline: String,
    pub reason: GenBetaBetaResponseReasoningDeadlineParamReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningDeadlineParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningExperimental {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub persistent: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningItem {
    pub id: String,
    pub summary: Vec<Box<GenBetaBetaResponseReasoningItemSummary>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningItemAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<Vec<Box<GenBetaBetaResponseReasoningItemContent>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "encrypted_content"
    )]
    pub encryptedContent: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseReasoningItemStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningItemAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningItemContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningItemContentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningItemSummary {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningItemSummaryTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryPartAddedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaBetaResponseReasoningSummaryPartAddedEventPart>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningSummaryPartAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryPartAddedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryPartAddedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryPartAddedEventPart {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningSummaryPartAddedEventPartTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryPartDoneEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaBetaResponseReasoningSummaryPartDoneEventPart>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningSummaryPartDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryPartDoneEventAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseReasoningSummaryPartDoneEventStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryPartDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryPartDoneEventPart {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningSummaryPartDoneEventPartTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryTextDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningSummaryTextDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryTextDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryTextDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryTextDoneEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningSummaryTextDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryTextDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningSummaryTextDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningTextDeltaEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningTextDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningTextDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningTextDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningTextDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningTextDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningTextDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningTextDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseRefusalDeltaEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseRefusalDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseRefusalDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseRefusalDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseRefusalDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub refusal: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseRefusalDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseRefusalDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseRefusalDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReturnedInputAudio {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReturnedInputAudioTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_url"
    )]
    pub audioUrl: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Box<GenBetaBetaResponseReturnedInputAudioFormat>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReturnedInputAudioFormat {
    #[serde(rename = "type")]
    pub wireType: String,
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
pub struct GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReturnedVideoReference {
    pub execution: GenBetaBetaResponseReturnedVideoReferenceExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReturnedVideoReferenceTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpoint>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "video_id"
    )]
    pub videoId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallCommandAddedEvent {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseShellCallCommandAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallCommandAddedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallCommandAddedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallCommandDeltaEvent {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    pub delta: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseShellCallCommandDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallCommandDeltaEventAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallCommandDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallCommandDoneEvent {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseShellCallCommandDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallCommandDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallCommandDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallOutputContentDeltaEvent {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    pub delta: Box<GenBetaBetaResponseShellCallOutputContentDeltaEventDelta>,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseShellCallOutputContentDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallOutputContentDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallOutputContentDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallOutputContentDeltaEventDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stderr: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stdout: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallOutputContentDoneEvent {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub output: Vec<Box<GenBetaBetaResponseShellCallOutputContentDoneEventOutput>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseShellCallOutputContentDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallOutputContentDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallOutputContentDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseShellCallOutputContentDoneEventOutput {
    pub outcome: Value,
    pub stderr: String,
    pub stdout: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerAcceptedEvent {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub steer: Box<GenBetaBetaResponseSteerAcceptedEventSteer>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerAcceptedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerAcceptedEventSteer {
    pub id: String,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerEvent {
    pub input: GenBetaBetaResponseSteerEventInputUnion,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerFailedEvent {
    pub error: Box<GenBetaBetaResponseSteerFailedEventError>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub steer: Box<GenBetaBetaResponseSteerFailedEventSteer>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerFailedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerFailedEventError {
    pub code: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerFailedEventErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerFailedEventSteer {
    pub input: GenBetaBetaResponseSteerFailedEventSteerInputUnion,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerPendingEvent {
    pub reason: String,
    #[serde(rename = "required_input")]
    pub requiredInput: Vec<Value>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub steer: Box<GenBetaBetaResponseSteerPendingEventSteer>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerPendingEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerPendingEventSteer {
    pub id: String,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerRequiredInputComputerCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerRequiredInputComputerCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerRequiredInputCustomToolCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerRequiredInputCustomToolCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerRequiredInputFunctionCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerRequiredInputFunctionCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerRequiredInputMcpApprovalResponse {
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerRequiredInputMcpApprovalResponseTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerRequiredInputShellCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerRequiredInputShellCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseSteerRequiredInputToolSearchOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenBetaBetaResponseSteerRequiredInputToolSearchOutputExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseSteerRequiredInputToolSearchOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenBetaBetaResponseTextConfigVerbosityLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextDeltaEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub logprobs: Vec<Box<GenBetaBetaResponseTextDeltaEventLogprob>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseTextDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseTextDeltaEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextDeltaEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextDeltaEventLogprob {
    pub token: String,
    pub logprob: f64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "top_logprobs"
    )]
    pub topLogprobs: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub logprobs: Vec<Box<GenBetaBetaResponseTextDoneEventLogprob>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseTextDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseTextDoneEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextDoneEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextDoneEventLogprob {
    pub token: String,
    pub logprob: f64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "top_logprobs"
    )]
    pub topLogprobs: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolAudio {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseToolAudioTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_url"
    )]
    pub audioUrl: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Box<GenBetaBetaResponseToolAudioFormat>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenBetaBetaResponseToolAudioPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolAudioFormat {
    #[serde(rename = "type")]
    pub wireType: String,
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
pub struct GenBetaBetaResponseToolAudioPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseToolAudioPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseToolAudioPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolSearchCall {
    pub id: String,
    pub arguments: Value,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    pub execution: GenBetaBetaResponseToolSearchCallExecutionLiteral,
    pub status: GenBetaBetaResponseToolSearchCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseToolSearchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseToolSearchCallAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolSearchCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolSearchOutputItem {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    pub execution: GenBetaBetaResponseToolSearchOutputItemExecutionLiteral,
    pub status: GenBetaBetaResponseToolSearchOutputItemStatusLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseToolSearchOutputItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseToolSearchOutputItemAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolSearchOutputItemAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolSearchOutputItemParam {
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseToolSearchOutputItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseToolSearchOutputItemParamAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenBetaBetaResponseToolSearchOutputItemParamExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseToolSearchOutputItemParamStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolSearchOutputItemParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolUsage {
    #[serde(rename = "image_gen")]
    pub imageGen: Box<GenBetaBetaResponseToolUsageImageGen>,
    #[serde(rename = "web_search")]
    pub webSearch: Box<GenBetaBetaResponseToolUsageWebSearch>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolUsageImageGen {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Value,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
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
        rename = "output_tokens_details"
    )]
    pub outputTokensDetails: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolUsageWebSearch {
    #[serde(rename = "num_requests")]
    pub numRequests: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenBetaBetaResponseUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "output_tokens_details")]
    pub outputTokensDetails: Box<GenBetaBetaResponseUsageOutputTokensDetails>,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseUsageInputTokensDetails {
    #[serde(rename = "cache_write_tokens")]
    pub cacheWriteTokens: i64,
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cache_write_tokens_details"
    )]
    pub cacheWriteTokensDetails: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseUsageOutputTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoFrameOptions {
    pub fps: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub crop: Optional<Box<GenBetaBetaResponseVideoFrameOptionsCrop>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<Box<GenBetaBetaResponseVideoFrameOptionsSize>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoFrameOptionsCrop {
    pub height: i64,
    pub width: i64,
    pub x: i64,
    pub y: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoFrameOptionsSize {
    pub height: i64,
    pub width: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMedia {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenBetaBetaResponseVideoMediaAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Vec<Box<GenBetaBetaResponseVideoMediaFrame>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenBetaBetaResponseVideoMediaPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMediaAudio {
    #[serde(rename = "start_seconds")]
    pub startSeconds: f64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_url"
    )]
    pub audioUrl: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMediaFrame {
    #[serde(rename = "timestamp_seconds")]
    pub timestampSeconds: f64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMediaInput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenBetaBetaResponseVideoMediaInputAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Vec<Box<GenBetaBetaResponseVideoMediaInputFrame>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseVideoMediaInputPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMediaInputAudio {
    #[serde(rename = "audio_url")]
    pub audioUrl: String,
    #[serde(rename = "start_seconds")]
    pub startSeconds: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMediaInputFrame {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "timestamp_seconds")]
    pub timestampSeconds: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMediaInputPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMediaPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseVideoMediaPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponseVideoMediaPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadata {
    #[serde(rename = "duration_seconds")]
    pub durationSeconds: f64,
    #[serde(rename = "has_audio")]
    pub hasAudio: bool,
    pub height: i64,
    pub width: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "source_fps"
    )]
    pub sourceFps: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenBetaBetaResponseVideoMetadataCallExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoMetadataCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoMetadataCallAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "video_id"
    )]
    pub videoId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCallInput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenBetaBetaResponseVideoMetadataCallInputExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoMetadataCallInputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoMetadataCallInputAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "video_id"
    )]
    pub videoId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCallInputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenBetaBetaResponseVideoMetadataCallOutputExecutionLiteral,
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoMetadataCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoMetadataCallOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCallOutputInput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: GenBetaBetaResponseVideoMetadataCallOutputInputOutputUnion,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoMetadataCallOutputInputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoMetadataCallOutputInputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenBetaBetaResponseVideoMetadataCallOutputInputExecutionLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataCallOutputInputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoMetadataInput {
    #[serde(rename = "duration_seconds")]
    pub durationSeconds: f64,
    #[serde(rename = "has_audio")]
    pub hasAudio: bool,
    pub height: i64,
    pub width: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "source_fps"
    )]
    pub sourceFps: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseVideoReadCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoReadCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoReadCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compression: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "end_seconds"
    )]
    pub endSeconds: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenBetaBetaResponseVideoReadCallExecutionLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Box<GenBetaBetaResponseVideoFrameOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub modalities: Optional<Vec<GenBetaBetaResponseVideoReadCallModalitiesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "start_seconds"
    )]
    pub startSeconds: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "video_id"
    )]
    pub videoId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCallInput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "end_seconds")]
    pub endSeconds: f64,
    pub execution: GenBetaBetaResponseVideoReadCallInputExecutionLiteral,
    pub modalities: Vec<GenBetaBetaResponseVideoReadCallInputModalitiesItemLiteral>,
    #[serde(rename = "start_seconds")]
    pub startSeconds: f64,
    pub status: GenBetaBetaResponseVideoReadCallInputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoReadCallInputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoReadCallInputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compression: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Box<GenBetaBetaResponseVideoFrameOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "video_id"
    )]
    pub videoId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCallInputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenBetaBetaResponseVideoReadCallOutputExecutionLiteral,
    pub status: GenBetaBetaResponseVideoReadCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoReadCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoReadCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCallOutputInput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenBetaBetaResponseVideoReadCallOutputInputExecutionLiteral,
    pub output: GenBetaBetaResponseVideoReadCallOutputInputOutputUnion,
    pub status: GenBetaBetaResponseVideoReadCallOutputInputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoReadCallOutputInputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseVideoReadCallOutputInputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadCallOutputInputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseVideoReadTool {
    pub execution: GenBetaBetaResponseVideoReadToolExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseVideoReadToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebSearchCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseWebSearchCallCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebSearchCallCompletedEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebSearchCallCompletedEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebSearchCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseWebSearchCallInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebSearchCallInProgressEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebSearchCallInProgressEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebSearchCallSearchingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseWebSearchCallSearchingEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebSearchCallSearchingEventAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebSearchCallSearchingEventAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParam {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral>,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebsocketUserMessage {
    pub content: GenBetaBetaResponseWebsocketUserMessageContentUnion,
    pub role: GenBetaBetaResponseWebsocketUserMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebsocketUserMessageAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseWebsocketUserMessageStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenBetaBetaResponseWebsocketUserMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseWebsocketUserMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreate {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesClientEventResponseCreateTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "access_programs"
    )]
    pub accessPrograms: Optional<Box<GenBetaBetaResponsesClientEventResponseCreateAccessPrograms>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "background_options"
    )]
    pub backgroundOptions:
        Optional<Box<GenBetaBetaResponsesClientEventResponseCreateBackgroundOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "context_management"
    )]
    pub contextManagement: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub generate: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub image: Optional<Box<GenBetaBetaResponsesClientEventResponseCreateImage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_tool_calls"
    )]
    pub maxToolCalls: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Box<GenBetaBetaResponsesClientEventResponseCreateModeration>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "multi_agent"
    )]
    pub multiAgent: Optional<Box<GenBetaBetaResponsesClientEventResponseCreateMultiAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_response_id"
    )]
    pub previousResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Box<GenBetaBetaResponsePrompt>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_key"
    )]
    pub promptCacheKey: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions:
        Optional<Box<GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention:
        Optional<GenBetaBetaResponsesClientEventResponseCreatePromptCacheRetentionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaBetaResponsesClientEventResponseCreateReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "storage_routing"
    )]
    pub storageRouting: Optional<Box<GenBetaBetaResponsesClientEventResponseCreateStorageRouting>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_options"
    )]
    pub streamOptions: Optional<Box<GenBetaBetaResponsesClientEventResponseCreateStreamOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaBetaResponseTextConfig>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "top_logprobs"
    )]
    pub topLogprobs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<GenBetaBetaResponsesClientEventResponseCreateTruncationLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateAccessPrograms {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub cyber: Optional<GenBetaBetaResponsesClientEventResponseCreateAccessProgramsCyberLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateBackgroundOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completion_window"
    )]
    pub completionWindow: Optional<
        GenBetaBetaResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral,
    >,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "continuation_id"
    )]
    pub continuationId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateImage {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "context_compression"
    )]
    pub contextCompression:
        Optional<GenBetaBetaResponsesClientEventResponseCreateImageContextCompressionLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateModeration {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub policy: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateMultiAgent {
    pub enabled: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_concurrent_subagents"
    )]
    pub maxConcurrentSubagents: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "comparison_response_id"
    )]
    pub comparisonResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prewarm: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenBetaBetaResponsesClientEventResponseCreateReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaBetaResponsesClientEventResponseCreateReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "generate_summary"
    )]
    pub generateSummary:
        Optional<GenBetaBetaResponsesClientEventResponseCreateReasoningGenerateSummaryLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenBetaBetaResponsesClientEventResponseCreateReasoningSummaryLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateStorageRouting {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "routing_key"
    )]
    pub routingKey: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesClientEventResponseCreateStreamOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "include_obfuscation"
    )]
    pub includeObfuscation: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDelta {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioTranscriptDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDone {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioTranscriptDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseAudioWsDelta {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseAudioWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseAudioWsDone {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseAudioWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseAudioDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDone {
    pub code: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallCodeDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgressTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallInProgressEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallCompletedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpreting {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpretingTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterCallInterpretingEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompacting {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompactingTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCompactionCompactingEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseContentPartWsAdded {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Value,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseContentPartWsAddedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContentPartAddedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseContentPartWsDone {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Value,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseContentPartWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContentPartDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallInputDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDone {
    pub input: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallInputDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgressTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchCallInProgressEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchCallCompletedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearching {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearchingTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchCallSearchingEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionCallArgumentsDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDone {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionCallArgumentsDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgressTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallInProgressEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImage {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "partial_image_b64")]
    pub partialImageB64: String,
    #[serde(rename = "partial_image_index")]
    pub partialImageIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallPartialImageEventAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallCompletedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGenerating {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGeneratingTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseImageGenCallGeneratingEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseInWsProgress {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseInWsProgressTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInProgressEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallArgumentsDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDone {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallArgumentsDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgressTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallInProgressEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallCompletedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailed {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpCallFailedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgressTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpListToolsInProgressEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpListToolsCompletedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailed {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseMcpListToolsFailedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAdded {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAddedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemAddedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDone {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputItemDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAdded {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotation: Optional<Option<Value>>,
    #[serde(rename = "annotation_index")]
    pub annotationIndex: i64,
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAddedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputTextAnnotationAddedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAdded {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaBetaResponseReasoningSummaryPartAddedEventPart>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAddedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryPartAddedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDone {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaBetaResponseReasoningSummaryPartDoneEventPart>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryPartDoneEventAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<
        GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneStatusLiteral,
    >,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryTextDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDone {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningSummaryTextDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDelta {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningTextDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDone {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningTextDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseRefusalWsDelta {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseRefusalWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseRefusalDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseRefusalWsDone {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub refusal: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseRefusalWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseRefusalDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAdded {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAddedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallCommandAddedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDelta {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    pub delta: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallCommandDeltaEventAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDone {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallCommandDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDelta {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    pub delta: Box<GenBetaBetaResponseShellCallOutputContentDeltaEventDelta>,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallOutputContentDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDone {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub output: Vec<Box<GenBetaBetaResponseShellCallOutputContentDoneEventOutput>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseShellCallOutputContentDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseTextWsDelta {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub logprobs: Vec<Box<GenBetaBetaResponseTextDeltaEventLogprob>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseTextWsDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseTextDeltaEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseTextWsDone {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub logprobs: Vec<Box<GenBetaBetaResponseTextDoneEventLogprob>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseTextWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseTextDoneEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgressTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebSearchCallInProgressEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebSearchCallCompletedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearching {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearchingTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseWebSearchCallSearchingEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsCompleted {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWsCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCompletedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsCreated {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWsCreatedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCreatedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsError {
    pub error: Box<GenBetaBetaResponsesServerEventBetaResponseWsErrorError>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWsErrorTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponsesServerEventBetaResponseWsErrorAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sequence_number"
    )]
    pub sequenceNumber: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsErrorAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsErrorError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub details: Optional<Box<GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorDetails>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub headers: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub misalignment:
        Optional<Box<GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorMisalignment>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "buffer_id"
    )]
    pub bufferId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorMisalignment {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "detailed_explanation"
    )]
    pub detailedExplanation: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "error_type"
    )]
    pub errorType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "review_target"
    )]
    pub reviewTarget: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub steer: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsFailed {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWsFailedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFailedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsIncomplete {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWsIncompleteTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseIncompleteEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsesServerEventBetaResponseWsQueued {
    pub response: Box<GenBetaBetaResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponsesServerEventBetaResponseWsQueuedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseQueuedEventAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_id"
    )]
    pub streamId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaSkillReference {
    #[serde(rename = "skill_id")]
    pub skillId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaSkillReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolChoiceAllowed {
    pub mode: GenBetaBetaToolChoiceAllowedModeLiteral,
    pub tools: Vec<BTreeMap<String, Value>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolChoiceAllowedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolChoiceApplyPatch {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolChoiceApplyPatchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolChoiceCustom {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolChoiceCustomTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolChoiceFunction {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolChoiceFunctionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolChoiceMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolChoiceMcpTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolChoiceShell {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolChoiceShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolChoiceTypes {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolChoiceTypesTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaToolCodeInterpreterAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolDefinitionCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenBetaBetaToolDefinitionCodeInterpreterAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionEntry {
    pub definition: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionFunction {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolDefinitionFunctionTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaToolDefinitionFunctionAllowedCallersItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_schema"
    )]
    pub outputSchema: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolDefinitionImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenBetaBetaToolDefinitionImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenBetaBetaToolDefinitionImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<GenBetaBetaToolDefinitionImageGenerationComplexityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frame_count"
    )]
    pub frameCount: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frame_duration_ms"
    )]
    pub frameDurationMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_fidelity"
    )]
    pub inputFidelity: Optional<GenBetaBetaToolDefinitionImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask: Optional<Box<GenBetaBetaToolDefinitionImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<GenBetaBetaToolDefinitionImageGenerationModerationLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_compression"
    )]
    pub outputCompression: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenBetaBetaToolDefinitionImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenBetaBetaToolDefinitionImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<Box<GenBetaBetaToolDefinitionImageGenerationSvg>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionImageGenerationInputImageMask {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaBetaToolDefinitionImageGenerationSvgReasoning>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionImageGenerationSvgReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaBetaToolDefinitionImageGenerationSvgReasoningEffortLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolDefinitionMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolDefinitionMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaToolDefinitionMcpAllowedCallersItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub authorization: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_id"
    )]
    pub connectorId: Optional<GenBetaBetaToolDefinitionMcpConnectorIdLiteral>,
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
    pub requireApproval: Optional<Option<Value>>,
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
pub struct GenBetaBetaToolDefinitionProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolDefinitionProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenBetaBetaToolImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenBetaBetaToolImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<GenBetaBetaToolImageGenerationComplexityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frame_count"
    )]
    pub frameCount: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frame_duration_ms"
    )]
    pub frameDurationMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_fidelity"
    )]
    pub inputFidelity: Optional<GenBetaBetaToolImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask: Optional<Box<GenBetaBetaToolImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<GenBetaBetaToolImageGenerationModerationLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_compression"
    )]
    pub outputCompression: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenBetaBetaToolImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenBetaBetaToolImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<Box<GenBetaBetaToolImageGenerationSvg>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolImageGenerationInputImageMask {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaBetaToolImageGenerationSvgReasoning>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolImageGenerationSvgReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaBetaToolImageGenerationSvgReasoningEffortLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolLocalShell {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolLocalShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaToolMcpAllowedCallersItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub authorization: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_id"
    )]
    pub connectorId: Optional<GenBetaBetaToolMcpConnectorIdLiteral>,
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
    pub requireApproval: Optional<Option<Value>>,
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
pub struct GenBetaBetaToolProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolReferenceEntry {
    pub reference: GenBetaBetaToolReferenceEntryReferenceUnion,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolSearchOutputNamespaceTool {
    pub description: String,
    pub name: String,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolSearchOutputNamespaceToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaToolSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolSearchToolTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenBetaBetaToolSearchToolExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaWebSearchPreviewTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaWebSearchPreviewToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes:
        Optional<Vec<GenBetaBetaWebSearchPreviewToolSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Optional<GenBetaBetaWebSearchPreviewToolSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenBetaBetaWebSearchPreviewToolUserLocation>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaWebSearchPreviewToolUserLocation {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaWebSearchPreviewToolUserLocationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub region: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub timezone: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaWebSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaWebSearchToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_web_access"
    )]
    pub externalWebAccess: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Box<GenBetaBetaWebSearchToolFilters>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_settings"
    )]
    pub imageSettings: Optional<Box<GenBetaBetaWebSearchToolImageSettings>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes: Optional<Vec<GenBetaBetaWebSearchToolSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Optional<GenBetaBetaWebSearchToolSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenBetaBetaWebSearchToolUserLocation>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaWebSearchToolFilters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_domains"
    )]
    pub allowedDomains: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaWebSearchToolImageSettings {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caption: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_results"
    )]
    pub maxResults: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaWebSearchToolUserLocation {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub region: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenBetaBetaWebSearchToolUserLocationTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaCodeInterpreterTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaCodeInterpreterToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaEnvironmentEnvironmentResourceNone {
    #[serde(rename = "type")]
    pub wireType: GenBetaEnvironmentEnvironmentResourceNoneTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaEnvironmentEnvironmentResourceOpenAIHosted {
    pub id: String,
    #[serde(rename = "capability_directories")]
    pub capabilityDirectories: Vec<String>,
    pub files: Vec<Value>,
    pub network: Box<GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetwork>,
    pub packages: Box<GenBetaEnvironmentEnvironmentResourceOpenAIHostedPackages>,
    pub plugins: Vec<Value>,
    pub skills: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaEnvironmentEnvironmentResourceOpenAIHostedTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "container_size"
    )]
    pub containerSize:
        Optional<GenBetaEnvironmentEnvironmentResourceOpenAIHostedContainerSizeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub desktop: Optional<Box<GenBetaEnvironmentEnvironmentResourceOpenAIHostedDesktop>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaEnvironmentEnvironmentResourceOpenAIHostedDesktop {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetwork {
    pub access: GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetworkAccessLiteral,
    #[serde(rename = "allowed_domains")]
    pub allowedDomains: Vec<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaEnvironmentEnvironmentResourceOpenAIHostedPackages {
    pub npm: Vec<String>,
    pub python: Vec<String>,
    pub system: Vec<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaEnvironmentEnvironmentResourceSelfHosted {
    pub id: String,
    #[serde(rename = "capability_directories")]
    pub capabilityDirectories: Vec<String>,
    #[serde(rename = "remote_url")]
    pub remoteUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaEnvironmentEnvironmentResourceSelfHostedTypeLiteral,
    #[serde(rename = "workspace_directory")]
    pub workspaceDirectory: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaEnvironmentParamEnvironmentParamNone {
    #[serde(rename = "type")]
    pub wireType: GenBetaEnvironmentParamEnvironmentParamNoneTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaEnvironmentParamEnvironmentParamOpenAIHosted {
    #[serde(rename = "type")]
    pub wireType: GenBetaEnvironmentParamEnvironmentParamOpenAIHostedTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "capability_directories"
    )]
    pub capabilityDirectories: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "container_size"
    )]
    pub containerSize:
        Omittable<GenBetaEnvironmentParamEnvironmentParamOpenAIHostedContainerSizeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub desktop: Optional<Box<GenBetaEnvironmentParamEnvironmentParamOpenAIHostedDesktop>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub env: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "environment_id"
    )]
    pub environmentId: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "environment_template_id"
    )]
    pub environmentTemplateId: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub files: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub network: Optional<Box<GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetwork>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub packages: Optional<Box<GenBetaEnvironmentParamEnvironmentParamOpenAIHostedPackages>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub plugins: Optional<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "setup_commands"
    )]
    pub setupCommands: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaEnvironmentParamEnvironmentParamOpenAIHostedDesktop {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetwork {
    pub access: GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetworkAccessLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_domains"
    )]
    pub allowedDomains: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "blocked_domains"
    )]
    pub blockedDomains: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaEnvironmentParamEnvironmentParamOpenAIHostedPackages {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub npm: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub python: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub system: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaEnvironmentParamEnvironmentParamSelfHosted {
    #[serde(rename = "type")]
    pub wireType: GenBetaEnvironmentParamEnvironmentParamSelfHostedTypeLiteral,
    #[serde(rename = "workspace_directory")]
    pub workspaceDirectory: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "capability_directories"
    )]
    pub capabilityDirectories: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaFileSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaFileSearchToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_search"
    )]
    pub fileSearch: Optional<Box<GenBetaFileSearchToolFileSearch>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaFileSearchToolFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_num_results"
    )]
    pub maxNumResults: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ranking_options"
    )]
    pub rankingOptions: Optional<Box<GenBetaFileSearchToolFileSearchRankingOptions>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaFileSearchToolFileSearchRankingOptions {
    #[serde(rename = "score_threshold")]
    pub scoreThreshold: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ranker: Optional<GenBetaFileSearchToolFileSearchRankingOptionsRankerLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaFunctionTool {
    pub function: Box<GenSharedFunctionDefinition>,
    #[serde(rename = "type")]
    pub wireType: GenBetaFunctionToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedFunctionDefinition {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicBetaBetaResponseOutputItem = PublicBetaBetaResponseOutputItemUnion;
pub type PublicBetaBetaResponseReturnedInputContent =
    PublicBetaBetaResponseReturnedInputContentUnion;
pub type PublicBetaBetaResponseStatus = PublicBetaBetaResponseStatusLiteral;
pub type PublicBetaBetaResponseSteerErrorCode = String;
pub type PublicBetaBetaResponseSteerInput = PublicBetaBetaResponseSteerInputUnion;
pub type PublicBetaBetaResponseSteerInputContent = PublicBetaBetaResponseSteerInputContentUnion;
pub type PublicBetaBetaResponseSteerPendingReason = String;
pub type PublicBetaBetaResponseSteerRequiredInput = PublicBetaBetaResponseSteerRequiredInputUnion;
pub type PublicBetaBetaResponseStreamEvent = PublicBetaBetaResponseStreamEventUnion;
pub type PublicBetaBetaResponseUserInputContent = PublicBetaBetaResponseUserInputContentUnion;
pub type PublicBetaBetaResponseWebsocketInputItem = PublicBetaBetaResponseWebsocketInputItemUnion;
pub type PublicBetaBetaResponsesClientEvent = PublicBetaBetaResponsesClientEventUnion;
pub type PublicBetaBetaResponsesServerEvent = PublicBetaBetaResponsesServerEventUnion;
pub type PublicBetaBetaServiceTier = Option<PublicBetaBetaServiceTierValueLiteral>;
pub type PublicBetaBetaTool = PublicBetaBetaToolUnion;
pub type PublicBetaBetaToolChoiceOptions = PublicBetaBetaToolChoiceOptionsLiteral;
pub type PublicBetaBetaToolDefinition = PublicBetaBetaToolDefinitionUnion;
pub type PublicBetaBetaToolReference = PublicBetaBetaToolReferenceUnion;
pub type PublicBetaBetaToolUpdate = PublicBetaBetaToolUpdateUnion;
pub type PublicBetaBetaToolUpdateEntry = PublicBetaBetaToolUpdateEntryUnion;
pub type PublicBetaEnvironment = PublicBetaEnvironmentUnion;
pub type PublicBetaEnvironmentParam = PublicBetaEnvironmentParamUnion;
impl std::fmt::Debug for GenBetaBetaApplyPatchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaApplyPatchTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaApplyPatchToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaApplyPatchToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaApplyPatchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaApplyPatchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaClockTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaClockTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaClockToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaClockToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerUsePreviewTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerUsePreviewTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerUsePreviewToolEnvironmentLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerUsePreviewToolEnvironmentLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerUsePreviewToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerUsePreviewToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaEasyInputMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaEasyInputMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaEasyInputMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaEasyInputMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolRankingOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolRankingOptionsHybridSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolRankingOptionsHybridSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolRankingOptionsRankerLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolRankingOptionsRankerLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionShellTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionShellTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionShellToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionShellToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionShellToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionShellToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaHostedToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaHostedToolReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaHostedToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaHostedToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaIncrementalToolUpdate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaIncrementalToolUpdate { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaNamespaceTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaNamespaceToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceToolReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaNamespaceToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaNamespaceToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplaceToolUpdate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplaceToolUpdate { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponse { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAccessPrograms {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAccessPrograms { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAccessProgramsCyberLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioTranscriptDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioTranscriptDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioTranscriptDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioTranscriptDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioTranscriptDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioTranscriptDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioTranscriptDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioTranscriptDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioTranscriptDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioTranscriptDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseAudioTranscriptDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseAudioTranscriptDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClientVideoReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClientVideoReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClientVideoReferenceExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClientVideoReferenceExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClientVideoReferencePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClientVideoReferencePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseClientVideoReferencePromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClientVideoReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClientVideoReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallOutputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallOutputParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallOutputParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallOutputParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCodeDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCodeDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCodeDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCodeDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCodeDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCodeDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCodeDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCodeDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCodeDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCompletedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCompletedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallInProgressEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallInProgressEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallInterpretingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallInterpretingEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallInterpretingEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallInterpretingEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterCallInterpretingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterCallInterpretingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionCompactingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionCompactingEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionCompactingEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionCompactingEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionCompactingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionCompactingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompletedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompletedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputItemAcknowledgedSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputItemAcknowledgedSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputItemAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputItemAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputScreenshot {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputScreenshot { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputScreenshotTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputScreenshotTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallPendingSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallPendingSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseConfigurationUpdateItemParamReasoningEffortLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartAddedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartAddedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferAppendedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferAppendedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferAppendedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferAppendedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferAudio { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferAudioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferAudioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferDeleteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferDeleteEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferDeleteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferDeleteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferDeletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferDeletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferDeletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferDeletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConversation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConversation { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCreatedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCreatedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCurrentTimeReminder {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCurrentTimeReminder { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCurrentTimeReminderAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCurrentTimeReminderAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCurrentTimeReminderParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCurrentTimeReminderParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCurrentTimeReminderParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCurrentTimeReminderParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCurrentTimeReminderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCurrentTimeReminderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallInputDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallInputDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallInputDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallInputDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallInputDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallInputDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallInputDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallInputDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallInputDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallInputDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallInputDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallInputDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputItemOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputItemOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseErrorEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseErrorEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseErrorEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseErrorEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseErrorEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseErrorEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseErrorMisalignment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseErrorMisalignment { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFailedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFailedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallCompletedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallCompletedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallInProgressEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallInProgressEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallSearchingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallSearchingEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallSearchingEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallSearchingEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchCallSearchingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchCallSearchingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallResult { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionCallArgumentsDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionCallArgumentsDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionCallArgumentsDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionCallArgumentsDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionCallArgumentsDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionCallArgumentsDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionCallArgumentsDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionCallArgumentsDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionCallArgumentsDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionCallArgumentsDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionCallArgumentsDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionCallArgumentsDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellCallOutputContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellCallOutputContent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutputOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseHostedVideoReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseHostedVideoReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseHostedVideoReferenceExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseHostedVideoReferenceExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseHostedVideoReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseHostedVideoReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageContextCompressionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageContextCompressionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallCompletedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallCompletedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallGeneratingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallGeneratingEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallGeneratingEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallGeneratingEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallGeneratingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallGeneratingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallInProgressEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallInProgressEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallPartialImageEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallPartialImageEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallPartialImageEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallPartialImageEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseImageGenCallPartialImageEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseImageGenCallPartialImageEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInProgressEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInProgressEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseIncompleteDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseIncompleteDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseIncompleteDetailsReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseIncompleteDetailsReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseIncompleteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseIncompleteEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseIncompleteEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseIncompleteEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseIncompleteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseIncompleteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectFailedEventError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectFailedEventError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectFailedEventErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectFailedEventErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInjectFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInjectFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFile { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFilePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFilePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFilePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFilePromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFilePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFilePromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioURL {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioURL { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioURLTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioURLTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioUrlPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioUrlPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioUrlPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFile { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileContent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileContentDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileContentDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileContentPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileContentPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileContentPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileContentPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileContentPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileContentPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFilePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFilePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFilePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFilePromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFilePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFilePromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImageContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImageContent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImageContentPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImageContentPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImageContentPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImageContentPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImageContentPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImageContentPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImageContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImageContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImagePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImagePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImagePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImagePromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImagePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImagePromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputImageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemAdditionalToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemAdditionalToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemAgentMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemAgentMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemAgentMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemAgentMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemAgentMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemAgentMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemApplyPatchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemApplyPatchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParam { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamAgent
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamAgent { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemCompactionTrigger {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemCompactionTrigger { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemCompactionTriggerAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemCompactionTriggerAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemCompactionTriggerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemCompactionTriggerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemComputerCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemComputerCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemComputerCallOutputAcknowledgedSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputItemComputerCallOutputAcknowledgedSafetyCheck { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemComputerCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemComputerCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemComputerCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemComputerCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemComputerCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemComputerCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemFunctionCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemFunctionCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemFunctionCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemFunctionCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemFunctionCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetails { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemImageGenerationCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemItemReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemItemReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemItemReferenceAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemItemReferenceAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemItemReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemItemReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpApprovalRequestAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpApprovalRequestAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpApprovalResponseAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpApprovalResponseAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpListToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpListToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallOutputActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallOutputActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallOutputOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallOutputOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallOutputOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallOutputOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemMultiAgentCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemMultiAgentCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemProgramAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemProgramAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemProgramOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemProgramOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemToolSearchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemToolSearchCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemToolSearchCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemToolSearchCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemToolSearchCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemToolSearchCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemToolSearchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemToolSearchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputItemToolSearchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputItemToolSearchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextContent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextContentPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextContentPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextContentPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextContentPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextContentPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextContentPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTransformation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTransformation { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTransformationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTransformationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTransformationReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTransformationReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputTransformationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputTransformationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInstructionsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInstructionsUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallArgumentsDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallArgumentsDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallArgumentsDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallArgumentsDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallArgumentsDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallArgumentsDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallArgumentsDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallArgumentsDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallArgumentsDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallArgumentsDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallArgumentsDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallArgumentsDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallCompletedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallCompletedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallFailedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallFailedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallInProgressEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallInProgressEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsCompletedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsCompletedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsFailedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsFailedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsInProgressEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsInProgressEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMcpListToolsInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMcpListToolsInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMediaUserMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMediaUserMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMediaUserMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMediaUserMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseMediaUserMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseMediaUserMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseModeration { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAddedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAddedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAdditionalToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAdditionalToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAgentMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAgentMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAgentMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAgentMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemAgentMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemAgentMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetails { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemImageGenerationCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpApprovalRequestAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpApprovalRequestAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpApprovalResponseAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpApprovalResponseAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpListToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpListToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCallOutputActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCallOutputActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemMultiAgentCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemMultiAgentCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemProgramAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemProgramAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemProgramOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemProgramOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputItemProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputItemProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputRefusal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputRefusal { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputRefusalTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputRefusalTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextAnnotationAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextAnnotationAddedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEventAgent { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitation { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePath {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePath { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitation { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseOutputTextAnnotationAddedEventAnnotationValueUnion { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextAnnotationAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextAnnotationAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsePrompt {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsePrompt { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsePromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsePromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsePromptCacheOptionsModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsePromptCacheOptionsModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsePromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsePromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsePromptCacheRetentionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsePromptCacheRetentionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseQueuedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseQueuedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseQueuedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseQueuedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseQueuedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseQueuedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningContextLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningContextLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadline {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadline { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineParamReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineParamReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningGenerateSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningGenerateSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemContent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemSummary {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemSummary { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemSummaryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemSummaryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartAddedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartAddedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartAddedEventPart {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartAddedEventPart { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartAddedEventPartTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartAddedEventPartTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartDoneEventPart {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartDoneEventPart { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartDoneEventPartTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartDoneEventPartTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartDoneEventStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartDoneEventStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryTextDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryTextDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryTextDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryTextDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningSummaryTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningSummaryTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningTextDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningTextDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningTextDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningTextDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseRefusalDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseRefusalDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseRefusalDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseRefusalDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseRefusalDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseRefusalDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseRefusalDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseRefusalDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseRefusalDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseRefusalDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseRefusalDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseRefusalDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedInputAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedInputAudio { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedInputAudioFormat {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedInputAudioFormat { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedInputAudioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedInputAudioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedVideoReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedVideoReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedVideoReferenceExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedVideoReferenceExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReturnedVideoReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReturnedVideoReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseServiceTierValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseServiceTierValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandAddedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandAddedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallCommandDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallCommandDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDeltaEventDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDeltaEventDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDoneEventOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDoneEventOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseShellCallOutputContentDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseShellCallOutputContentDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerAcceptedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerAcceptedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerAcceptedEventSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerAcceptedEventSteer { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerAcceptedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerAcceptedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerEventInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerEventInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerFailedEventError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerFailedEventError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerFailedEventErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerFailedEventErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerFailedEventSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerFailedEventSteer { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerFailedEventSteerInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerFailedEventSteerInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerPendingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerPendingEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerPendingEventSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerPendingEventSteer { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerPendingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerPendingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputComputerCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputComputerCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputComputerCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputComputerCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputCustomToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputCustomToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputCustomToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputFunctionCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputToolSearchOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputToolSearchOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputToolSearchOutputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseSteerRequiredInputToolSearchOutputExecutionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseSteerRequiredInputToolSearchOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseSteerRequiredInputToolSearchOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextConfig { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextConfigVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextConfigVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDeltaEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDeltaEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDeltaEventLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDeltaEventLogprob { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDoneEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDoneEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDoneEventLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDoneEventLogprob { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolAudio { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolAudioFormat {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolAudioFormat { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolAudioPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolAudioPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolAudioPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolAudioPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolAudioPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolAudioPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolAudioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolAudioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolUsageImageGen {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolUsageImageGen { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolUsageWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolUsageWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseTruncationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseTruncationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseUsageInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseUsageInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseUsageOutputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseUsageOutputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoFrameOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoFrameOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoFrameOptionsCrop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoFrameOptionsCrop { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoFrameOptionsSize {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoFrameOptionsSize { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMedia {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMedia { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaAudio { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaFrame {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaFrame { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaInput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaInputAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaInputAudio { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaInputFrame {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaInputFrame { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaInputPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaInputPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaInputPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMediaPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMediaPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadata {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadata { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallInput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallInputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallInputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputInput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputInputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputInputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputInputOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputInputOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoMetadataInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoMetadataInput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallInput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallInputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallInputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallInputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallInputModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallInputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallInputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputInput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputInputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputInputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputInputOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputInputOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputInputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputInputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadToolExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadToolExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseVideoReadToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseVideoReadToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallCompletedEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallCompletedEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallInProgressEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallInProgressEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallSearchingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallSearchingEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallSearchingEventAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallSearchingEventAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebSearchCallSearchingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebSearchCallSearchingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParam
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParam { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamAgent
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamAgent { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketInputItemBetaResponsesCustomToolCallOutputItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebsocketUserMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketUserMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebsocketUserMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketUserMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebsocketUserMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketUserMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebsocketUserMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketUserMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebsocketUserMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketUserMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseWebsocketUserMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseWebsocketUserMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreate { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateAccessPrograms {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateAccessPrograms { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesClientEventResponseCreateAccessProgramsCyberLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateBackgroundOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateBackgroundOptions { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateImage { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesClientEventResponseCreateImageContextCompressionLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesClientEventResponseCreateImageContextCompressionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateModeration { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateMultiAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateMultiAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreatePromptCacheRetentionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesClientEventResponseCreatePromptCacheRetentionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateReasoningContextLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateReasoningContextLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesClientEventResponseCreateReasoningGenerateSummaryLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesClientEventResponseCreateReasoningGenerateSummaryLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateStorageRouting {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateStorageRouting { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateStreamOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateStreamOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateTruncationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateTruncationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesClientEventResponseCreateTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesClientEventResponseCreateTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseAudioTranscriptWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseAudioWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseAudioWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseAudioWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseAudioWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseAudioWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseAudioWsDone { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseAudioWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseAudioWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDelta { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDone { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallCodeWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgress
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgress { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallInWsProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompleted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpreting
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpreting { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpretingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCodeInterpreterCallWsInterpretingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompacting {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompacting { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompactingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseCompactionWsCompactingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseContentPartWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseContentPartWsAdded { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseContentPartWsAddedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseContentPartWsAddedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseContentPartWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseContentPartWsDone { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseContentPartWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseContentPartWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDelta { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseCustomToolCallInputWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgress { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseFileSearchCallInWsProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearching {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearching { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearchingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseFileSearchCallWsSearchingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDelta { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDone { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseFunctionCallArgumentsWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgress { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseImageGenCallInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImage { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImageTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseImageGenCallPartialWsImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGenerating {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGenerating { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGeneratingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseImageGenCallWsGeneratingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseInWsProgress { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseInWsProgressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseInWsProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpCallArgumentsWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgress { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpCallInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompletedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpCallWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailed { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpCallWsFailedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgress { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpListToolsInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailed { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseMcpListToolsWsFailedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAdded { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAddedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseOutputItemWsAddedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDone { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseOutputItemWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAdded { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAddedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseOutputTextAnnotationWsAddedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAdded { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAddedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsAddedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDone { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneStatusLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryPartWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDelta { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDone { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseReasoningSummaryTextWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDone { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseReasoningTextWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseRefusalWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseRefusalWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseRefusalWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseRefusalWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseRefusalWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseRefusalWsDone { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseRefusalWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseRefusalWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAdded { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAddedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsAddedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseShellCallCommandWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDelta { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDone { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseShellCallOutputContentWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseTextWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseTextWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseTextWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseTextWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseTextWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseTextWsDone { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseTextWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseTextWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgress { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWebSearchCallInWsProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearching {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearching { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearchingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponsesServerEventBetaResponseWebSearchCallWsSearchingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsCompleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsCompletedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsCreated { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsCreatedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsCreatedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsErrorAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsErrorAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsErrorError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsErrorError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorMisalignment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsErrorErrorMisalignment { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsFailed { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsIncomplete {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsIncomplete { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsIncompleteTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsIncompleteTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsQueued {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsQueued { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponsesServerEventBetaResponseWsQueuedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponsesServerEventBetaResponseWsQueuedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaSkillReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaSkillReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaSkillReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaSkillReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceAllowed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceAllowed { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceAllowedModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceAllowedModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceAllowedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceAllowedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceApplyPatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceApplyPatch { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceApplyPatchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceApplyPatchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceCustom { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceCustomTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceCustomTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceFunctionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceMcp { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceShell { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceTypes {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceTypes { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolChoiceTypesTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolChoiceTypesTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolCodeInterpreterAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolCodeInterpreterAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionCodeInterpreterAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionCodeInterpreterAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionEntry {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionEntry { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionFunctionAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionFunctionAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionFunctionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationInputFidelityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationSvgReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationSvgReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationSvgReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationSvgReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionMcp { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionMcpRequireApprovalValueArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionMcpRequireApprovalValueArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolDefinitionProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolDefinitionProgrammaticToolCallingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationInputFidelityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationSvgReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationSvgReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationSvgReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationSvgReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolLocalShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolLocalShell { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolLocalShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolLocalShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolMcp { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolMcpRequireApprovalValueArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolMcpRequireApprovalValueArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolProgrammaticToolCallingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolReferenceEntry {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolReferenceEntry { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolReferenceEntryReferenceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolReferenceEntryReferenceUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolSearchOutputNamespaceTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchOutputNamespaceTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolSearchOutputNamespaceToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchOutputNamespaceToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolSearchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolSearchToolExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchToolExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolSearchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolUserLocationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolFilters { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolImageSettings {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolImageSettings { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolUserLocationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaCodeInterpreterTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaCodeInterpreterTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaCodeInterpreterToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaCodeInterpreterToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceNone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceNone { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceNoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceNoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceOpenAIHosted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceOpenAIHosted { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceOpenAIHostedContainerSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaEnvironmentEnvironmentResourceOpenAIHostedContainerSizeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceOpenAIHostedDesktop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceOpenAIHostedDesktop { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetwork {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetwork { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetworkAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaEnvironmentEnvironmentResourceOpenAIHostedNetworkAccessLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceOpenAIHostedPackages {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceOpenAIHostedPackages { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceOpenAIHostedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceOpenAIHostedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceSelfHosted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceSelfHosted { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentEnvironmentResourceSelfHostedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentEnvironmentResourceSelfHostedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamNone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamNone { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamNoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamNoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamOpenAIHosted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamOpenAIHosted { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamOpenAIHostedContainerSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaEnvironmentParamEnvironmentParamOpenAIHostedContainerSizeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamOpenAIHostedDesktop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamOpenAIHostedDesktop { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetwork {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetwork { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetworkAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaEnvironmentParamEnvironmentParamOpenAIHostedNetworkAccessLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamOpenAIHostedPackages {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamOpenAIHostedPackages { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamOpenAIHostedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamOpenAIHostedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamSelfHosted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamSelfHosted { .. }")
    }
}
impl std::fmt::Debug for GenBetaEnvironmentParamEnvironmentParamSelfHostedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaEnvironmentParamEnvironmentParamSelfHostedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaFileSearchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaFileSearchTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaFileSearchToolFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaFileSearchToolFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaFileSearchToolFileSearchRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaFileSearchToolFileSearchRankingOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaFileSearchToolFileSearchRankingOptionsRankerLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaFileSearchToolFileSearchRankingOptionsRankerLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaFileSearchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaFileSearchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaFunctionTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaFunctionTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaFunctionToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedFunctionDefinition {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedFunctionDefinition { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseOutputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseOutputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseReturnedInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseReturnedInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseSteerInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseSteerInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseSteerInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseSteerInputUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseSteerRequiredInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseSteerRequiredInputUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseStreamEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseStreamEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseUserInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseUserInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseWebsocketInputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseWebsocketInputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponsesClientEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponsesClientEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponsesServerEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponsesServerEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaServiceTierValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaServiceTierValueLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaToolChoiceOptionsLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaToolChoiceOptionsLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaToolDefinitionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaToolDefinitionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaToolReferenceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaToolReferenceUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaToolUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaToolUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaToolUpdateEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaToolUpdateEntryUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaToolUpdateUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaToolUpdateUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaEnvironmentParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaEnvironmentParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaEnvironmentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaEnvironmentUnion { .. }")
    }
}
