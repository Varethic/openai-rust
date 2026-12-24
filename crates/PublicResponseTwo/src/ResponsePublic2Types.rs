// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesEasyInputMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesEasyInputMessageRoleLiteral {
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
pub enum GenResponsesEasyInputMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallTypeLiteral {
    #[serde(rename = "apply_patch_call")]
    ApplyPatchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseAudioDeltaEventTypeLiteral {
    #[serde(rename = "response.audio.delta")]
    ResponseAudioDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseAudioDoneEventTypeLiteral {
    #[serde(rename = "response.audio.done")]
    ResponseAudioDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseAudioTranscriptDeltaEventTypeLiteral {
    #[serde(rename = "response.audio.transcript.delta")]
    ResponseAudioTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseAudioTranscriptDoneEventTypeLiteral {
    #[serde(rename = "response.audio.transcript.done")]
    ResponseAudioTranscriptDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClientVideoReferenceExecutionLiteral {
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClientVideoReferencePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClientVideoReferencePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClientVideoReferenceTypeLiteral {
    #[serde(rename = "input_video_reference")]
    InputVideoReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClockCallOutputParamTypeLiteral {
    #[serde(rename = "clock_call_output")]
    ClockCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClockCallOutputTypeLiteral {
    #[serde(rename = "clock_call_output")]
    ClockCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClockCallParamTypeLiteral {
    #[serde(rename = "clock_call")]
    ClockCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClockCallTypeLiteral {
    #[serde(rename = "clock_call")]
    ClockCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCodeInterpreterCallCodeDeltaEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.delta")]
    ResponseCodeInterpreterCallCodeDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCodeInterpreterCallCodeDoneEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.done")]
    ResponseCodeInterpreterCallCodeDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCodeInterpreterCallCompletedEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.completed")]
    ResponseCodeInterpreterCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCodeInterpreterCallInProgressEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.in_progress")]
    ResponseCodeInterpreterCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCodeInterpreterCallInterpretingEventTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.interpreting")]
    ResponseCodeInterpreterCallInterpreting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCodeInterpreterToolCallStatusLiteral {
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
pub enum GenResponsesResponseCodeInterpreterToolCallTypeLiteral {
    #[serde(rename = "code_interpreter_call")]
    CodeInterpreterCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCompactionCompactingEventTypeLiteral {
    #[serde(rename = "response.compaction.compacting")]
    ResponseCompactionCompacting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCompactionItemParamTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCompactionItemTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCompletedEventTypeLiteral {
    #[serde(rename = "response.completed")]
    ResponseCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallOutputItemStatusLiteral {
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
pub enum GenResponsesResponseComputerToolCallOutputItemTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallOutputScreenshotTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallTypeLiteral {
    #[serde(rename = "computer_call")]
    ComputerCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseConfigurationUpdateItemParamTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseConfigurationUpdateItemTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartAddedEventTypeLiteral {
    #[serde(rename = "response.content_part.added")]
    ResponseContentPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartDoneEventTypeLiteral {
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreatedEventTypeLiteral {
    #[serde(rename = "response.created")]
    ResponseCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCurrentTimeReminderParamTypeLiteral {
    #[serde(rename = "current_time_reminder")]
    CurrentTimeReminder,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCurrentTimeReminderTypeLiteral {
    #[serde(rename = "current_time_reminder")]
    CurrentTimeReminder,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallInputDeltaEventTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.delta")]
    ResponseCustomToolCallInputDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallInputDoneEventTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.done")]
    ResponseCustomToolCallInputDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallItemTypeLiteral {
    #[serde(rename = "custom_tool_call")]
    CustomToolCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallOutputItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallOutputItemTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallTypeLiteral {
    #[serde(rename = "custom_tool_call")]
    CustomToolCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseErrorCodeLiteral {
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
pub enum GenResponsesResponseErrorEventTypeLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFailedEventTypeLiteral {
    #[serde(rename = "response.failed")]
    ResponseFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFileSearchCallCompletedEventTypeLiteral {
    #[serde(rename = "response.file_search_call.completed")]
    ResponseFileSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFileSearchCallInProgressEventTypeLiteral {
    #[serde(rename = "response.file_search_call.in_progress")]
    ResponseFileSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFileSearchCallSearchingEventTypeLiteral {
    #[serde(rename = "response.file_search_call.searching")]
    ResponseFileSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFileSearchToolCallStatusLiteral {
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
pub enum GenResponsesResponseFileSearchToolCallTypeLiteral {
    #[serde(rename = "file_search_call")]
    FileSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionCallArgumentsDeltaEventTypeLiteral {
    #[serde(rename = "response.function_call_arguments.delta")]
    ResponseFunctionCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionCallArgumentsDoneEventTypeLiteral {
    #[serde(rename = "response.function_call_arguments.done")]
    ResponseFunctionCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallTypeLiteral {
    #[serde(rename = "shell_call")]
    ShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallItemTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallOutputItemCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallOutputItemCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallOutputItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallOutputItemTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionWebSearchActionFindTypeLiteral {
    #[serde(rename = "find_in_page")]
    FindInPage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionWebSearchActionOpenPageTypeLiteral {
    #[serde(rename = "open_page")]
    OpenPage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionWebSearchActionSearchTypeLiteral {
    #[serde(rename = "search")]
    Search,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionWebSearchStatusLiteral {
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
pub enum GenResponsesResponseFunctionWebSearchTypeLiteral {
    #[serde(rename = "web_search_call")]
    WebSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseHostedVideoReferenceExecutionLiteral {
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseHostedVideoReferencePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseHostedVideoReferenceTypeLiteral {
    #[serde(rename = "input_video_reference")]
    InputVideoReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseImageContextCompressionLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseImageGenCallCompletedEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.completed")]
    ResponseImageGenerationCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseImageGenCallGeneratingEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.generating")]
    ResponseImageGenerationCallGenerating,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseImageGenCallInProgressEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.in_progress")]
    ResponseImageGenerationCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseImageGenCallPartialImageEventTypeLiteral {
    #[serde(rename = "response.image_generation_call.partial_image")]
    ResponseImageGenerationCallPartialImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInProgressEventTypeLiteral {
    #[serde(rename = "response.in_progress")]
    ResponseInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseIncompleteDetailsReasonLiteral {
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
pub enum GenResponsesResponseIncompleteEventTypeLiteral {
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioFilePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioFilePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioFileTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioFormatEncodedAudioFormatParamTypeLiteral {
    #[serde(rename = "audio/wav")]
    AudioWav,
    #[serde(rename = "audio/mpeg")]
    AudioMpeg,
    #[serde(rename = "audio/mp4")]
    AudioMp4,
    #[serde(rename = "audio/webm")]
    AudioWebm,
    #[serde(rename = "audio/ogg")]
    AudioOgg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioFormatRawAudioFormatParamTypeLiteral {
    #[serde(rename = "audio/pcm")]
    AudioPcm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioInputAudioFormatLiteral {
    #[serde(rename = "mp3")]
    Mp3,
    #[serde(rename = "wav")]
    Wav,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioURLTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioUrlPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputAudioUrlPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFileContentDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFileContentPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFileContentPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFileContentTypeLiteral {
    #[serde(rename = "input_file")]
    InputFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFileDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFilePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFilePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputFileTypeLiteral {
    #[serde(rename = "input_file")]
    InputFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputImageContentDetailLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "original")]
    Original,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputImageContentPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputImageContentPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputImageContentTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputImagePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputImagePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputImageTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemAdditionalToolsRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemApplyPatchCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemApplyPatchCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemApplyPatchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemApplyPatchCallTypeLiteral {
    #[serde(rename = "apply_patch_call")]
    ApplyPatchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemCompactionTriggerTypeLiteral {
    #[serde(rename = "compaction_trigger")]
    CompactionTrigger,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemComputerCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemComputerCallOutputTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemFunctionCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemImageGenerationCallOutputFormatLiteral {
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
pub enum GenResponsesResponseInputItemImageGenerationCallQualityLiteral {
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
pub enum GenResponsesResponseInputItemImageGenerationCallStatusLiteral {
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
pub enum GenResponsesResponseInputItemImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemItemReferenceTypeLiteral {
    #[serde(rename = "item_reference")]
    ItemReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemMcpCallStatusLiteral {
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
pub enum GenResponsesResponseInputItemMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemShellCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemShellCallTypeLiteral {
    #[serde(rename = "shell_call")]
    ShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemToolSearchCallExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemToolSearchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputItemToolSearchCallTypeLiteral {
    #[serde(rename = "tool_search_call")]
    ToolSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputMessageItemRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputMessageItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputMessageItemTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTextContentPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTextContentPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTextContentTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTextPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTextPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTextTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTransformationActionLiteral {
    #[serde(rename = "removed")]
    Removed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseInputTransformationReasonLiteral {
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
pub enum GenResponsesResponseInputTransformationTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemAdditionalToolsRoleLiteral {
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
pub enum GenResponsesResponseItemAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral {
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemImageGenerationCallOutputFormatLiteral {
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
pub enum GenResponsesResponseItemImageGenerationCallQualityLiteral {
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
pub enum GenResponsesResponseItemImageGenerationCallStatusLiteral {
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
pub enum GenResponsesResponseItemImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemMcpCallStatusLiteral {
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
pub enum GenResponsesResponseItemMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseItemProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseLocalEnvironmentTypeLiteral {
    #[serde(rename = "local")]
    Local,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpCallArgumentsDeltaEventTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.delta")]
    ResponseMcpCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpCallArgumentsDoneEventTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.done")]
    ResponseMcpCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpCallCompletedEventTypeLiteral {
    #[serde(rename = "response.mcp_call.completed")]
    ResponseMcpCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpCallFailedEventTypeLiteral {
    #[serde(rename = "response.mcp_call.failed")]
    ResponseMcpCallFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpCallInProgressEventTypeLiteral {
    #[serde(rename = "response.mcp_call.in_progress")]
    ResponseMcpCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpListToolsCompletedEventTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.completed")]
    ResponseMcpListToolsCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpListToolsFailedEventTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.failed")]
    ResponseMcpListToolsFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMcpListToolsInProgressEventTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.in_progress")]
    ResponseMcpListToolsInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMediaUserMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseMediaUserMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseModelArm2Literal {
    #[serde(rename = "o1-pro")]
    O1Pro,
    #[serde(rename = "o1-pro-2025-03-19")]
    O1Pro20250319,
    #[serde(rename = "o3-pro")]
    O3Pro,
    #[serde(rename = "o3-pro-2025-06-10")]
    O3Pro20250610,
    #[serde(rename = "o3-deep-research")]
    O3DeepResearch,
    #[serde(rename = "o3-deep-research-2025-06-26")]
    O3DeepResearch20250626,
    #[serde(rename = "o4-mini-deep-research")]
    O4MiniDeepResearch,
    #[serde(rename = "o4-mini-deep-research-2025-06-26")]
    O4MiniDeepResearch20250626,
    #[serde(rename = "computer-use-preview")]
    ComputerUsePreview,
    #[serde(rename = "computer-use-preview-2025-03-11")]
    ComputerUsePreview20250311,
    #[serde(rename = "gpt-5.5-pro")]
    Gpt55Pro,
    #[serde(rename = "gpt-5.5-pro-2026-04-23")]
    Gpt55Pro20260423,
    #[serde(rename = "gpt-5-codex")]
    Gpt5Codex,
    #[serde(rename = "gpt-5-pro")]
    Gpt5Pro,
    #[serde(rename = "gpt-5-pro-2025-10-06")]
    Gpt5Pro20251006,
    #[serde(rename = "gpt-5.1-codex-max")]
    Gpt51CodexMax,
    #[serde(rename = "gpt-daybreak-blue-latest")]
    GptDaybreakBlueLatest,
    #[serde(rename = "gpt-daybreak-red-latest")]
    GptDaybreakRedLatest,
    #[serde(rename = "gpt-5.6-cyber")]
    Gpt56Cyber,
    #[serde(rename = "gpt-6-cyber")]
    Gpt6Cyber,
    #[serde(rename = "gpt-rosalind-research")]
    GptRosalindResearch,
    #[serde(rename = "gpt-6-rosalind")]
    Gpt6Rosalind,
    #[serde(rename = "gpt-6.2-astra-law")]
    Gpt62AstraLaw,
    #[serde(rename = "gpt-6.3-astra-law")]
    Gpt63AstraLaw,
    #[serde(rename = "gpt-6-astra-healthcare")]
    Gpt6AstraHealthcare,
    #[serde(rename = "gpt-6.1-sol-healthcare")]
    Gpt61SolHealthcare,
    #[serde(rename = "gpt-6.2-astra-healthcare")]
    Gpt62AstraHealthcare,
    #[serde(rename = "gpt-6.2-sol-healthcare")]
    Gpt62SolHealthcare,
    #[serde(rename = "gpt-6.3-astra-healthcare")]
    Gpt63AstraHealthcare,
    #[serde(rename = "gpt-6.1-terra-healthcare")]
    Gpt61TerraHealthcare,
    #[serde(rename = "gpt-6-luna-healthcare")]
    Gpt6LunaHealthcare,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseObjectLiteral {
    #[serde(rename = "response")]
    Response,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemAddedEventTypeLiteral {
    #[serde(rename = "response.output_item.added")]
    ResponseOutputItemAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemAdditionalToolsRoleLiteral {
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
pub enum GenResponsesResponseOutputItemAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemDoneEventTypeLiteral {
    #[serde(rename = "response.output_item.done")]
    ResponseOutputItemDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemImageGenerationCallOutputFormatLiteral {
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
pub enum GenResponsesResponseOutputItemImageGenerationCallQualityLiteral {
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
pub enum GenResponsesResponseOutputItemImageGenerationCallStatusLiteral {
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
pub enum GenResponsesResponseOutputItemImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemMcpCallStatusLiteral {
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
pub enum GenResponsesResponseOutputItemMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputItemProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputRefusalTypeLiteral {
    #[serde(rename = "refusal")]
    Refusal,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral
{
    #[serde(rename = "container_file_citation")]
    ContainerFileCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral {
    #[serde(rename = "file_citation")]
    FileCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral {
    #[serde(rename = "file_path")]
    FilePath,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral {
    #[serde(rename = "url_citation")]
    UrlCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputTextAnnotationAddedEventTypeLiteral {
    #[serde(rename = "response.output_text.annotation.added")]
    ResponseOutputTextAnnotationAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputTextTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseQueuedEventTypeLiteral {
    #[serde(rename = "response.queued")]
    ResponseQueued,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningDeadlineParamReasonLiteral {
    #[serde(rename = "activated")]
    Activated,
    #[serde(rename = "turn_start")]
    TurnStart,
    #[serde(rename = "updated")]
    Updated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningDeadlineParamTypeLiteral {
    #[serde(rename = "reasoning_deadline")]
    ReasoningDeadline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningDeadlineReasonLiteral {
    #[serde(rename = "activated")]
    Activated,
    #[serde(rename = "turn_start")]
    TurnStart,
    #[serde(rename = "updated")]
    Updated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningDeadlineTypeLiteral {
    #[serde(rename = "reasoning_deadline")]
    ReasoningDeadline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemContentTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemSummaryTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningSummaryPartAddedEventPartTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningSummaryPartAddedEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.added")]
    ResponseReasoningSummaryPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningSummaryPartDoneEventPartTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningSummaryPartDoneEventStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningSummaryPartDoneEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.done")]
    ResponseReasoningSummaryPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningSummaryTextDeltaEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.delta")]
    ResponseReasoningSummaryTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningSummaryTextDoneEventTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.done")]
    ResponseReasoningSummaryTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningTextDeltaEventTypeLiteral {
    #[serde(rename = "response.reasoning_text.delta")]
    ResponseReasoningTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningTextDoneEventTypeLiteral {
    #[serde(rename = "response.reasoning_text.done")]
    ResponseReasoningTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseRefusalDeltaEventTypeLiteral {
    #[serde(rename = "response.refusal.delta")]
    ResponseRefusalDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseRefusalDoneEventTypeLiteral {
    #[serde(rename = "response.refusal.done")]
    ResponseRefusalDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReturnedInputAudioPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReturnedInputAudioTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReturnedVideoReferenceExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReturnedVideoReferenceTypeLiteral {
    #[serde(rename = "input_video_reference")]
    InputVideoReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseServiceTierValueLiteral {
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
pub enum GenResponsesResponseShellCallCommandAddedEventTypeLiteral {
    #[serde(rename = "response.shell_call_command.added")]
    ResponseShellCallCommandAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseShellCallCommandDeltaEventTypeLiteral {
    #[serde(rename = "response.shell_call_command.delta")]
    ResponseShellCallCommandDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseShellCallCommandDoneEventTypeLiteral {
    #[serde(rename = "response.shell_call_command.done")]
    ResponseShellCallCommandDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseShellCallOutputContentDeltaEventTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.delta")]
    ResponseShellCallOutputContentDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseShellCallOutputContentDoneEventTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.done")]
    ResponseShellCallOutputContentDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseStatusLiteral {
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
pub enum GenResponsesResponseSteerAcceptedEventTypeLiteral {
    #[serde(rename = "response.steer.accepted")]
    ResponseSteerAccepted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerEventTypeLiteral {
    #[serde(rename = "response.steer")]
    ResponseSteer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerFailedEventErrorTypeLiteral {
    #[serde(rename = "invalid_request_error")]
    InvalidRequestError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerFailedEventTypeLiteral {
    #[serde(rename = "response.steer.failed")]
    ResponseSteerFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerPendingEventTypeLiteral {
    #[serde(rename = "response.steer.pending")]
    ResponseSteerPending,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputComputerCallOutputTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputShellCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputToolSearchOutputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseSteerRequiredInputToolSearchOutputTypeLiteral {
    #[serde(rename = "tool_search_output")]
    ToolSearchOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseTextConfigVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseTextDeltaEventTypeLiteral {
    #[serde(rename = "response.output_text.delta")]
    ResponseOutputTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseTextDoneEventTypeLiteral {
    #[serde(rename = "response.output_text.done")]
    ResponseOutputTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolAudioPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolAudioPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolAudioTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchCallExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchCallTypeLiteral {
    #[serde(rename = "tool_search_call")]
    ToolSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemParamExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemParamTypeLiteral {
    #[serde(rename = "tool_search_output")]
    ToolSearchOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemTypeLiteral {
    #[serde(rename = "tool_search_output")]
    ToolSearchOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMediaInputPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMediaInputPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMediaPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMediaPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallInputTypeLiteral {
    #[serde(rename = "video_metadata_call")]
    VideoMetadataCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallOutputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallOutputInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallOutputInputTypeLiteral {
    #[serde(rename = "video_metadata_call_output")]
    VideoMetadataCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallOutputTypeLiteral {
    #[serde(rename = "video_metadata_call_output")]
    VideoMetadataCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoMetadataCallTypeLiteral {
    #[serde(rename = "video_metadata_call")]
    VideoMetadataCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallInputModalitiesItemLiteral {
    #[serde(rename = "frames")]
    Frames,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallInputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallInputTypeLiteral {
    #[serde(rename = "video_read_call")]
    VideoReadCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallModalitiesItemLiteral {
    #[serde(rename = "frames")]
    Frames,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallOutputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallOutputInputExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallOutputInputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallOutputInputTypeLiteral {
    #[serde(rename = "video_read_call_output")]
    VideoReadCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallOutputTypeLiteral {
    #[serde(rename = "video_read_call_output")]
    VideoReadCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadCallTypeLiteral {
    #[serde(rename = "video_read_call")]
    VideoReadCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseWebSearchCallCompletedEventTypeLiteral {
    #[serde(rename = "response.web_search_call.completed")]
    ResponseWebSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseWebSearchCallInProgressEventTypeLiteral {
    #[serde(rename = "response.web_search_call.in_progress")]
    ResponseWebSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseWebSearchCallSearchingEventTypeLiteral {
    #[serde(rename = "response.web_search_call.searching")]
    ResponseWebSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicResponsesResponseIncludableLiteral {
    #[serde(rename = "file_search_call.results")]
    FileSearchCallResults,
    #[serde(rename = "web_search_call.results")]
    WebSearchCallResults,
    #[serde(rename = "web_search_call.action.sources")]
    WebSearchCallActionSources,
    #[serde(rename = "message.input_image.image_url")]
    MessageInputImageImageUrl,
    #[serde(rename = "computer_call_output.output.image_url")]
    ComputerCallOutputOutputImageUrl,
    #[serde(rename = "code_interpreter_call.outputs")]
    CodeInterpreterCallOutputs,
    #[serde(rename = "reasoning.encrypted_content")]
    ReasoningEncryptedContent,
    #[serde(rename = "message.output_text.logprobs")]
    MessageOutputTextLogprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicResponsesResponseStatusLiteral {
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
pub enum GenResponsesResponseCustomToolCallOutputItemOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseCustomToolCallOutputItemOutputUnion {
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
pub enum GenResponsesResponseCustomToolCallOutputOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseCustomToolCallOutputOutputUnion {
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
pub enum GenResponsesResponseFunctionToolCallItemCallerValueUnion {
    Alternative1(Box<GenResponsesResponseFunctionToolCallCallerDirect>),
    Alternative2(Box<GenResponsesResponseFunctionToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionToolCallItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionToolCallCallerProgram>>(&value)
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
pub enum GenResponsesResponseFunctionToolCallOutputItemCallerValueUnion {
    Alternative1(Box<GenResponsesResponseFunctionToolCallOutputItemCallerDirect>),
    Alternative2(Box<GenResponsesResponseFunctionToolCallOutputItemCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionToolCallOutputItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionToolCallOutputItemCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseFunctionToolCallOutputItemCallerProgram>,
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
pub enum GenResponsesResponseFunctionToolCallOutputItemOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionToolCallOutputItemOutputUnion {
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
pub enum GenResponsesResponseFunctionWebSearchActionUnion {
    Alternative1(Box<GenResponsesResponseFunctionWebSearchActionSearch>),
    Alternative2(Box<GenResponsesResponseFunctionWebSearchActionOpenPage>),
    Alternative3(Box<GenResponsesResponseFunctionWebSearchActionFind>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionWebSearchActionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionWebSearchActionSearch>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionWebSearchActionOpenPage>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionWebSearchActionFind>>(&value)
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
pub enum GenResponsesResponseInstructionsUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseInstructionsUnion {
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
pub enum GenResponsesResponseOutputTextAnnotationAddedEventAnnotationValueUnion {
    Alternative1(Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitation>),
    Alternative2(Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitation>),
    Alternative3(
        Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation>,
    ),
    Alternative4(Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePath>),
}

impl<'de> Deserialize<'de>
    for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationValueUnion
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitation>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitation>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePath>,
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
pub enum GenResponsesResponseSteerEventInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseSteerEventInputUnion {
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
pub enum GenResponsesResponseSteerFailedEventSteerInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseSteerFailedEventSteerInputUnion {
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
pub enum PublicResponsesResponseInputAudioContentUnion {
    Alternative1(Box<GenResponsesResponseInputAudioURL>),
    Alternative2(Box<GenResponsesResponseInputAudioFile>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseInputAudioContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputAudioURL>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputAudioFile>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseInputAudioFormatUnion {
    Alternative1(Box<GenResponsesResponseInputAudioFormatEncodedAudioFormatParam>),
    Alternative2(Box<GenResponsesResponseInputAudioFormatRawAudioFormatParam>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseInputAudioFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseInputAudioFormatEncodedAudioFormatParam>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputAudioFormatRawAudioFormatParam>>(&value)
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
pub enum PublicResponsesResponseInputContentUnion {
    Alternative1(Box<GenResponsesResponseInputText>),
    Alternative2(Box<GenResponsesResponseInputImage>),
    Alternative3(Box<GenResponsesResponseInputFile>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputImage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputFile>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseInputItemUnion {
    Alternative1(Box<GenResponsesEasyInputMessage>),
    Alternative2(Box<GenResponsesResponseInputItemMessage>),
    Alternative3(Box<GenResponsesResponseOutputMessage>),
    Alternative4(Box<GenResponsesResponseFileSearchToolCall>),
    Alternative5(Box<GenResponsesResponseComputerToolCall>),
    Alternative6(Box<GenResponsesResponseInputItemComputerCallOutput>),
    Alternative7(Box<GenResponsesResponseFunctionWebSearch>),
    Alternative8(Box<GenResponsesResponseFunctionToolCall>),
    Alternative9(Box<GenResponsesResponseInputItemFunctionCallOutput>),
    Alternative10(Box<GenResponsesResponseInputItemToolSearchCall>),
    Alternative11(Box<GenResponsesResponseToolSearchOutputItemParam>),
    Alternative12(Box<GenResponsesResponseInputItemAdditionalTools>),
    Alternative13(Box<GenResponsesResponseConfigurationUpdateItemParam>),
    Alternative14(Box<GenResponsesResponseReasoningItem>),
    Alternative15(Box<GenResponsesResponseReasoningDeadlineParam>),
    Alternative16(Box<GenResponsesResponseCurrentTimeReminderParam>),
    Alternative17(Box<GenResponsesResponseClockCallParam>),
    Alternative18(Box<GenResponsesResponseClockCallOutputParam>),
    Alternative19(Box<GenResponsesResponseCompactionItemParam>),
    Alternative20(Box<GenResponsesResponseInputItemImageGenerationCall>),
    Alternative21(Box<GenResponsesResponseCodeInterpreterToolCall>),
    Alternative22(Box<GenResponsesResponseInputItemLocalShellCall>),
    Alternative23(Box<GenResponsesResponseInputItemLocalShellCallOutput>),
    Alternative24(Box<GenResponsesResponseInputItemShellCall>),
    Alternative25(Box<GenResponsesResponseInputItemShellCallOutput>),
    Alternative26(Box<GenResponsesResponseInputItemApplyPatchCall>),
    Alternative27(Box<GenResponsesResponseInputItemApplyPatchCallOutput>),
    Alternative28(Box<GenResponsesResponseInputItemMcpListTools>),
    Alternative29(Box<GenResponsesResponseInputItemMcpApprovalRequest>),
    Alternative30(Box<GenResponsesResponseInputItemMcpApprovalResponse>),
    Alternative31(Box<GenResponsesResponseInputItemMcpCall>),
    Alternative32(Box<GenResponsesResponseCustomToolCallOutput>),
    Alternative33(Box<GenResponsesResponseCustomToolCall>),
    Alternative34(Box<GenResponsesResponseInputItemCompactionTrigger>),
    Alternative35(Box<GenResponsesResponseInputItemItemReference>),
    Alternative36(Box<GenResponsesResponseInputItemProgram>),
    Alternative37(Box<GenResponsesResponseInputItemProgramOutput>),
    Alternative38(Box<GenResponsesResponseMediaUserMessage>),
    Alternative39(Box<GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParam>),
    Alternative40(Box<GenResponsesResponseVideoMetadataCallInput>),
    Alternative41(Box<GenResponsesResponseVideoReadCallInput>),
    Alternative42(Box<GenResponsesResponseVideoMetadataCallOutputInput>),
    Alternative43(Box<GenResponsesResponseVideoReadCallOutputInput>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseInputItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesEasyInputMessage>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemMessage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputMessage>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseComputerToolCall>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemComputerCallOutput>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionWebSearch>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionToolCall>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemFunctionCallOutput>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemToolSearchCall>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolSearchOutputItemParam>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemAdditionalTools>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseConfigurationUpdateItemParam>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningItem>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningDeadlineParam>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCurrentTimeReminderParam>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCallParam>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCallOutputParam>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompactionItemParam>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemImageGenerationCall>>(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemLocalShellCall>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemLocalShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemShellCall>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemApplyPatchCall>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemApplyPatchCallOutput>>(&value)
        {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemMcpListTools>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemMcpApprovalRequest>>(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemMcpApprovalResponse>>(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemMcpCall>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutput>>(&value) {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCall>>(&value) {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseInputItemCompactionTrigger>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemItemReference>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemProgram>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputItemProgramOutput>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseMediaUserMessage>>(&value) {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParam>,
        >(&value)
        {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoMetadataCallInput>>(&value) {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadCallInput>>(&value) {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseVideoMetadataCallOutputInput>>(&value)
        {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadCallOutputInput>>(&value)
        {
            return Ok(Self::Alternative43(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseItemUnion {
    Alternative1(Box<GenResponsesResponseInputMessageItem>),
    Alternative2(Box<GenResponsesResponseOutputMessage>),
    Alternative3(Box<GenResponsesResponseFileSearchToolCall>),
    Alternative4(Box<GenResponsesResponseComputerToolCall>),
    Alternative5(Box<GenResponsesResponseComputerToolCallOutputItem>),
    Alternative6(Box<GenResponsesResponseFunctionWebSearch>),
    Alternative7(Box<GenResponsesResponseFunctionToolCallItem>),
    Alternative8(Box<GenResponsesResponseFunctionToolCallOutputItem>),
    Alternative9(Box<GenResponsesResponseToolSearchCall>),
    Alternative10(Box<GenResponsesResponseToolSearchOutputItem>),
    Alternative11(Box<GenResponsesResponseItemAdditionalTools>),
    Alternative12(Box<GenResponsesResponseConfigurationUpdateItem>),
    Alternative13(Box<GenResponsesResponseReasoningItem>),
    Alternative14(Box<GenResponsesResponseReasoningDeadline>),
    Alternative15(Box<GenResponsesResponseCurrentTimeReminder>),
    Alternative16(Box<GenResponsesResponseClockCall>),
    Alternative17(Box<GenResponsesResponseClockCallOutput>),
    Alternative18(Box<GenResponsesResponseItemProgram>),
    Alternative19(Box<GenResponsesResponseItemProgramOutput>),
    Alternative20(Box<GenResponsesResponseCompactionItem>),
    Alternative21(Box<GenResponsesResponseItemImageGenerationCall>),
    Alternative22(Box<GenResponsesResponseCodeInterpreterToolCall>),
    Alternative23(Box<GenResponsesResponseItemLocalShellCall>),
    Alternative24(Box<GenResponsesResponseItemLocalShellCallOutput>),
    Alternative25(Box<GenResponsesResponseFunctionShellToolCall>),
    Alternative26(Box<GenResponsesResponseFunctionShellToolCallOutput>),
    Alternative27(Box<GenResponsesResponseApplyPatchToolCall>),
    Alternative28(Box<GenResponsesResponseApplyPatchToolCallOutput>),
    Alternative29(Box<GenResponsesResponseItemMcpListTools>),
    Alternative30(Box<GenResponsesResponseItemMcpApprovalRequest>),
    Alternative31(Box<GenResponsesResponseItemMcpApprovalResponse>),
    Alternative32(Box<GenResponsesResponseItemMcpCall>),
    Alternative33(Box<GenResponsesResponseCustomToolCallItem>),
    Alternative34(Box<GenResponsesResponseCustomToolCallOutputItem>),
    Alternative35(Box<GenResponsesResponseVideoMetadataCall>),
    Alternative36(Box<GenResponsesResponseVideoReadCall>),
    Alternative37(Box<GenResponsesResponseVideoMetadataCallOutput>),
    Alternative38(Box<GenResponsesResponseVideoReadCallOutput>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputMessageItem>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputMessage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseComputerToolCall>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionWebSearch>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionToolCallItem>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolSearchCall>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolSearchOutputItem>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemAdditionalTools>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseConfigurationUpdateItem>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningItem>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningDeadline>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCurrentTimeReminder>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCall>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCallOutput>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemProgram>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemProgramOutput>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompactionItem>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemImageGenerationCall>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemLocalShellCall>>(&value) {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemLocalShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCall>>(&value) {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCall>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemMcpListTools>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemMcpApprovalRequest>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemMcpApprovalResponse>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseItemMcpCall>>(&value) {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallItem>>(&value) {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoMetadataCall>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadCall>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoMetadataCallOutput>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadCallOutput>>(&value) {
            return Ok(Self::Alternative38(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseOutputItemUnion {
    Alternative1(Box<GenResponsesResponseOutputMessage>),
    Alternative2(Box<GenResponsesResponseFileSearchToolCall>),
    Alternative3(Box<GenResponsesResponseFunctionToolCall>),
    Alternative4(Box<GenResponsesResponseFunctionToolCallOutputItem>),
    Alternative5(Box<GenResponsesResponseFunctionWebSearch>),
    Alternative6(Box<GenResponsesResponseComputerToolCall>),
    Alternative7(Box<GenResponsesResponseComputerToolCallOutputItem>),
    Alternative8(Box<GenResponsesResponseReasoningItem>),
    Alternative9(Box<GenResponsesResponseReasoningDeadline>),
    Alternative10(Box<GenResponsesResponseCurrentTimeReminder>),
    Alternative11(Box<GenResponsesResponseClockCall>),
    Alternative12(Box<GenResponsesResponseClockCallOutput>),
    Alternative13(Box<GenResponsesResponseOutputItemProgram>),
    Alternative14(Box<GenResponsesResponseOutputItemProgramOutput>),
    Alternative15(Box<GenResponsesResponseToolSearchCall>),
    Alternative16(Box<GenResponsesResponseToolSearchOutputItem>),
    Alternative17(Box<GenResponsesResponseOutputItemAdditionalTools>),
    Alternative18(Box<GenResponsesResponseCompactionItem>),
    Alternative19(Box<GenResponsesResponseOutputItemImageGenerationCall>),
    Alternative20(Box<GenResponsesResponseCodeInterpreterToolCall>),
    Alternative21(Box<GenResponsesResponseOutputItemLocalShellCall>),
    Alternative22(Box<GenResponsesResponseOutputItemLocalShellCallOutput>),
    Alternative23(Box<GenResponsesResponseFunctionShellToolCall>),
    Alternative24(Box<GenResponsesResponseFunctionShellToolCallOutput>),
    Alternative25(Box<GenResponsesResponseApplyPatchToolCall>),
    Alternative26(Box<GenResponsesResponseApplyPatchToolCallOutput>),
    Alternative27(Box<GenResponsesResponseOutputItemMcpCall>),
    Alternative28(Box<GenResponsesResponseOutputItemMcpListTools>),
    Alternative29(Box<GenResponsesResponseOutputItemMcpApprovalRequest>),
    Alternative30(Box<GenResponsesResponseOutputItemMcpApprovalResponse>),
    Alternative31(Box<GenResponsesResponseCustomToolCall>),
    Alternative32(Box<GenResponsesResponseCustomToolCallOutputItem>),
    Alternative33(Box<GenResponsesResponseVideoMetadataCall>),
    Alternative34(Box<GenResponsesResponseVideoMetadataCallOutput>),
    Alternative35(Box<GenResponsesResponseVideoReadCall>),
    Alternative36(Box<GenResponsesResponseVideoReadCallOutput>),
    Alternative37(Box<GenResponsesResponseConfigurationUpdateItem>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseOutputItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputMessage>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionToolCall>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionWebSearch>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseComputerToolCall>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningItem>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningDeadline>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCurrentTimeReminder>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCall>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCallOutput>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemProgram>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemProgramOutput>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolSearchCall>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolSearchOutputItem>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemAdditionalTools>>(&value)
        {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompactionItem>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseOutputItemImageGenerationCall>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemLocalShellCall>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseOutputItemLocalShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCall>>(&value) {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCall>>(&value) {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemMcpCall>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemMcpListTools>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseOutputItemMcpApprovalRequest>>(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseOutputItemMcpApprovalResponse>>(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCall>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoMetadataCall>>(&value) {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoMetadataCallOutput>>(&value) {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadCall>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadCallOutput>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseConfigurationUpdateItem>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseReturnedInputContentUnion {
    Alternative1(Box<GenResponsesResponseInputText>),
    Alternative2(Box<GenResponsesResponseInputImage>),
    Alternative3(Box<GenResponsesResponseInputFile>),
    Alternative4(Box<GenResponsesResponseReturnedInputAudio>),
    Alternative5(Box<GenResponsesResponseReturnedVideoReference>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseReturnedInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputImage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputFile>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReturnedInputAudio>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReturnedVideoReference>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseSteerInputContentUnion {
    Alternative1(Box<GenResponsesResponseInputTextContent>),
    Alternative2(Box<GenResponsesResponseInputImageContent>),
    Alternative3(Box<GenResponsesResponseInputFileContent>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseSteerInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputTextContent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputImageContent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputFileContent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseSteerInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseSteerInputUnion {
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
pub enum PublicResponsesResponseSteerRequiredInputUnion {
    Alternative1(Box<GenResponsesResponseSteerRequiredInputFunctionCallOutput>),
    Alternative2(Box<GenResponsesResponseSteerRequiredInputCustomToolCallOutput>),
    Alternative3(Box<GenResponsesResponseSteerRequiredInputComputerCallOutput>),
    Alternative4(Box<GenResponsesResponseSteerRequiredInputShellCallOutput>),
    Alternative5(Box<GenResponsesResponseSteerRequiredInputApplyPatchCallOutput>),
    Alternative6(Box<GenResponsesResponseSteerRequiredInputToolSearchOutput>),
    Alternative7(Box<GenResponsesResponseSteerRequiredInputMcpApprovalResponse>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseSteerRequiredInputUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseSteerRequiredInputFunctionCallOutput>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseSteerRequiredInputCustomToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseSteerRequiredInputComputerCallOutput>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseSteerRequiredInputShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseSteerRequiredInputApplyPatchCallOutput>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseSteerRequiredInputToolSearchOutput>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseSteerRequiredInputMcpApprovalResponse>>(&value)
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
pub enum PublicResponsesResponseStreamEventUnion {
    Alternative1(Box<GenResponsesResponseAudioDeltaEvent>),
    Alternative2(Box<GenResponsesResponseAudioDoneEvent>),
    Alternative3(Box<GenResponsesResponseAudioTranscriptDeltaEvent>),
    Alternative4(Box<GenResponsesResponseAudioTranscriptDoneEvent>),
    Alternative5(Box<GenResponsesResponseCodeInterpreterCallCodeDeltaEvent>),
    Alternative6(Box<GenResponsesResponseCodeInterpreterCallCodeDoneEvent>),
    Alternative7(Box<GenResponsesResponseCodeInterpreterCallCompletedEvent>),
    Alternative8(Box<GenResponsesResponseCodeInterpreterCallInProgressEvent>),
    Alternative9(Box<GenResponsesResponseCodeInterpreterCallInterpretingEvent>),
    Alternative10(Box<GenResponsesResponseCompactionCompactingEvent>),
    Alternative11(Box<GenResponsesResponseCompletedEvent>),
    Alternative12(Box<GenResponsesResponseContentPartAddedEvent>),
    Alternative13(Box<GenResponsesResponseContentPartDoneEvent>),
    Alternative14(Box<GenResponsesResponseCreatedEvent>),
    Alternative15(Box<GenResponsesResponseErrorEvent>),
    Alternative16(Box<GenResponsesResponseFileSearchCallCompletedEvent>),
    Alternative17(Box<GenResponsesResponseFileSearchCallInProgressEvent>),
    Alternative18(Box<GenResponsesResponseFileSearchCallSearchingEvent>),
    Alternative19(Box<GenResponsesResponseFunctionCallArgumentsDeltaEvent>),
    Alternative20(Box<GenResponsesResponseFunctionCallArgumentsDoneEvent>),
    Alternative21(Box<GenResponsesResponseShellCallCommandAddedEvent>),
    Alternative22(Box<GenResponsesResponseShellCallCommandDeltaEvent>),
    Alternative23(Box<GenResponsesResponseShellCallCommandDoneEvent>),
    Alternative24(Box<GenResponsesResponseShellCallOutputContentDeltaEvent>),
    Alternative25(Box<GenResponsesResponseShellCallOutputContentDoneEvent>),
    Alternative26(Box<GenResponsesResponseInProgressEvent>),
    Alternative27(Box<GenResponsesResponseFailedEvent>),
    Alternative28(Box<GenResponsesResponseIncompleteEvent>),
    Alternative29(Box<GenResponsesResponseOutputItemAddedEvent>),
    Alternative30(Box<GenResponsesResponseOutputItemDoneEvent>),
    Alternative31(Box<GenResponsesResponseReasoningSummaryPartAddedEvent>),
    Alternative32(Box<GenResponsesResponseReasoningSummaryPartDoneEvent>),
    Alternative33(Box<GenResponsesResponseReasoningSummaryTextDeltaEvent>),
    Alternative34(Box<GenResponsesResponseReasoningSummaryTextDoneEvent>),
    Alternative35(Box<GenResponsesResponseReasoningTextDeltaEvent>),
    Alternative36(Box<GenResponsesResponseReasoningTextDoneEvent>),
    Alternative37(Box<GenResponsesResponseRefusalDeltaEvent>),
    Alternative38(Box<GenResponsesResponseRefusalDoneEvent>),
    Alternative39(Box<GenResponsesResponseTextDeltaEvent>),
    Alternative40(Box<GenResponsesResponseTextDoneEvent>),
    Alternative41(Box<GenResponsesResponseWebSearchCallCompletedEvent>),
    Alternative42(Box<GenResponsesResponseWebSearchCallInProgressEvent>),
    Alternative43(Box<GenResponsesResponseWebSearchCallSearchingEvent>),
    Alternative44(Box<GenResponsesResponseImageGenCallCompletedEvent>),
    Alternative45(Box<GenResponsesResponseImageGenCallGeneratingEvent>),
    Alternative46(Box<GenResponsesResponseImageGenCallInProgressEvent>),
    Alternative47(Box<GenResponsesResponseImageGenCallPartialImageEvent>),
    Alternative48(Box<GenResponsesResponseMcpCallArgumentsDeltaEvent>),
    Alternative49(Box<GenResponsesResponseMcpCallArgumentsDoneEvent>),
    Alternative50(Box<GenResponsesResponseMcpCallCompletedEvent>),
    Alternative51(Box<GenResponsesResponseMcpCallFailedEvent>),
    Alternative52(Box<GenResponsesResponseMcpCallInProgressEvent>),
    Alternative53(Box<GenResponsesResponseMcpListToolsCompletedEvent>),
    Alternative54(Box<GenResponsesResponseMcpListToolsFailedEvent>),
    Alternative55(Box<GenResponsesResponseMcpListToolsInProgressEvent>),
    Alternative56(Box<GenResponsesResponseOutputTextAnnotationAddedEvent>),
    Alternative57(Box<GenResponsesResponseQueuedEvent>),
    Alternative58(Box<GenResponsesResponseCustomToolCallInputDeltaEvent>),
    Alternative59(Box<GenResponsesResponseCustomToolCallInputDoneEvent>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseStreamEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseAudioDeltaEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseAudioDoneEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseAudioTranscriptDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseAudioTranscriptDoneEvent>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCodeInterpreterCallCodeDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCodeInterpreterCallCodeDoneEvent>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCodeInterpreterCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCodeInterpreterCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCodeInterpreterCallInterpretingEvent>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompactionCompactingEvent>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompletedEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseContentPartAddedEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseContentPartDoneEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCreatedEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseErrorEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFileSearchCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFileSearchCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFileSearchCallSearchingEvent>>(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionCallArgumentsDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionCallArgumentsDoneEvent>>(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseShellCallCommandAddedEvent>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseShellCallCommandDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseShellCallCommandDoneEvent>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseShellCallOutputContentDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseShellCallOutputContentDoneEvent>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInProgressEvent>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFailedEvent>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseIncompleteEvent>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemAddedEvent>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputItemDoneEvent>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseReasoningSummaryPartAddedEvent>>(&value)
        {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseReasoningSummaryPartDoneEvent>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseReasoningSummaryTextDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseReasoningSummaryTextDoneEvent>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningTextDeltaEvent>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningTextDoneEvent>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseRefusalDeltaEvent>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseRefusalDoneEvent>>(&value) {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseTextDeltaEvent>>(&value) {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseTextDoneEvent>>(&value) {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseWebSearchCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseWebSearchCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseWebSearchCallSearchingEvent>>(&value)
        {
            return Ok(Self::Alternative43(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseImageGenCallCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative44(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseImageGenCallGeneratingEvent>>(&value)
        {
            return Ok(Self::Alternative45(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseImageGenCallInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative46(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseImageGenCallPartialImageEvent>>(&value)
        {
            return Ok(Self::Alternative47(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseMcpCallArgumentsDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative48(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseMcpCallArgumentsDoneEvent>>(&value)
        {
            return Ok(Self::Alternative49(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseMcpCallCompletedEvent>>(&value) {
            return Ok(Self::Alternative50(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseMcpCallFailedEvent>>(&value) {
            return Ok(Self::Alternative51(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseMcpCallInProgressEvent>>(&value) {
            return Ok(Self::Alternative52(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseMcpListToolsCompletedEvent>>(&value)
        {
            return Ok(Self::Alternative53(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseMcpListToolsFailedEvent>>(&value) {
            return Ok(Self::Alternative54(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseMcpListToolsInProgressEvent>>(&value)
        {
            return Ok(Self::Alternative55(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseOutputTextAnnotationAddedEvent>>(&value)
        {
            return Ok(Self::Alternative56(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseQueuedEvent>>(&value) {
            return Ok(Self::Alternative57(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallInputDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative58(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallInputDoneEvent>>(&value)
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
pub enum PublicResponsesResponseUserInputContentUnion {
    Alternative1(Box<GenResponsesResponseInputTextContent>),
    Alternative2(Box<GenResponsesResponseInputImageContent>),
    Alternative3(Box<GenResponsesResponseInputFileContent>),
    Alternative4(Box<GenResponsesResponseInputAudioURL>),
    Alternative5(Box<GenResponsesResponseInputAudioFile>),
    Alternative6(Box<GenResponsesResponseClientVideoReference>),
    Alternative7(Box<GenResponsesResponseHostedVideoReference>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseUserInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputTextContent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputImageContent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputFileContent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputAudioURL>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseInputAudioFile>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClientVideoReference>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseHostedVideoReference>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesEasyInputMessage {
    pub content: Value,
    pub role: GenResponsesEasyInputMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenResponsesEasyInputMessagePhaseLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesEasyInputMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "access_programs"
    )]
    pub accessPrograms: Optional<Box<GenResponsesResponseAccessPrograms>>,
    #[serde(rename = "created_at")]
    pub createdAt: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenResponsesResponseError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "incomplete_details"
    )]
    pub incompleteDetails: Optional<Box<GenResponsesResponseIncompleteDetails>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<GenResponsesResponseInstructionsUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: Value,
    pub object: GenResponsesResponseObjectLiteral,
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
    pub conversation: Optional<Box<GenResponsesResponseConversation>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub image: Optional<Box<GenResponsesResponseImage>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_transformations"
    )]
    pub inputTransformations: Optional<Vec<Box<GenResponsesResponseInputTransformation>>>,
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
    pub moderation: Optional<Box<GenResponsesResponseModeration>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_response_id"
    )]
    pub previousResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Box<GenResponsesResponsePrompt>>,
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
    pub promptCacheOptions: Optional<Box<GenResponsesResponsePromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention: Optional<GenResponsesResponsePromptCacheRetentionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenSharedReasoning>>,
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
    pub serviceTier: Optional<Option<GenResponsesResponseServiceTierValueLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenResponsesResponseTextConfig>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_usage"
    )]
    pub toolUsage: Optional<Box<GenResponsesResponseToolUsage>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "top_logprobs"
    )]
    pub topLogprobs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<GenResponsesResponseTruncationLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenResponsesResponseUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseAccessPrograms {
    pub cyber: GenResponsesResponseAccessProgramsCyberLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseApplyPatchToolCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub operation: Value,
    pub status: GenResponsesResponseApplyPatchToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallTypeLiteral,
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
pub struct GenResponsesResponseApplyPatchToolCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseApplyPatchToolCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallOutputTypeLiteral,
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
pub struct GenResponsesResponseAudioDeltaEvent {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseAudioDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseAudioDoneEvent {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseAudioDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseAudioTranscriptDeltaEvent {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseAudioTranscriptDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseAudioTranscriptDoneEvent {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseAudioTranscriptDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseClientVideoReference {
    pub execution: GenResponsesResponseClientVideoReferenceExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseClientVideoReferenceTypeLiteral,
    #[serde(rename = "video_id")]
    pub videoId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenResponsesResponseClientVideoReferencePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseClientVideoReferencePromptCacheBreakpoint {
    pub mode: GenResponsesResponseClientVideoReferencePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseClientVideoReferencePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseClockCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseClockCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseClockCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseClockCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseClockCallOutputParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseClockCallOutputParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseClockCallParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseClockCallParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCodeInterpreterCallCodeDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCodeInterpreterCallCodeDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCodeInterpreterCallCodeDoneEvent {
    pub code: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCodeInterpreterCallCodeDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCodeInterpreterCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCodeInterpreterCallCompletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCodeInterpreterCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCodeInterpreterCallInProgressEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCodeInterpreterCallInterpretingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCodeInterpreterCallInterpretingEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCodeInterpreterToolCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub outputs: Optional<Vec<Value>>,
    pub status: GenResponsesResponseCodeInterpreterToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCodeInterpreterToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCompactionCompactingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCompactionCompactingEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCompactionItem {
    pub id: String,
    #[serde(rename = "encrypted_content")]
    pub encryptedContent: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCompactionItemTypeLiteral,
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
pub struct GenResponsesResponseCompactionItemParam {
    #[serde(rename = "encrypted_content")]
    pub encryptedContent: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCompactionItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCompletedEvent {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCompletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "pending_safety_checks")]
    pub pendingSafetyChecks: Vec<Box<GenResponsesResponseComputerToolCallPendingSafetyCheck>>,
    pub status: GenResponsesResponseComputerToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub actions: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallOutputItem {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Box<GenResponsesResponseComputerToolCallOutputScreenshot>,
    pub status: GenResponsesResponseComputerToolCallOutputItemStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallOutputItemTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledged_safety_checks"
    )]
    pub acknowledgedSafetyChecks:
        Optional<Vec<Box<GenResponsesResponseComputerToolCallOutputItemAcknowledgedSafetyCheck>>>,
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
pub struct GenResponsesResponseComputerToolCallOutputItemAcknowledgedSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallOutputScreenshot {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallOutputScreenshotTypeLiteral,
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
pub struct GenResponsesResponseComputerToolCallPendingSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItem {
    pub id: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseConfigurationUpdateItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenResponsesResponseConfigurationUpdateItemReasoning>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenResponsesResponseConfigurationUpdateItemText>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseConfigurationUpdateItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenResponsesResponseConfigurationUpdateItemParamReasoning>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenResponsesResponseConfigurationUpdateItemParamText>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemParamReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental:
        Optional<Box<GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub persistent: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemParamText {
    pub format: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental:
        Optional<Box<GenResponsesResponseConfigurationUpdateItemReasoningExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemReasoningExperimental {
    pub persistent: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemText {
    pub format: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseContentPartAddedEvent {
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
    pub wireType: GenResponsesResponseContentPartAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseContentPartDoneEvent {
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
    pub wireType: GenResponsesResponseContentPartDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConversation {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreatedEvent {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCreatedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCurrentTimeReminder {
    pub id: String,
    #[serde(rename = "current_time")]
    pub currentTime: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCurrentTimeReminderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCurrentTimeReminderParam {
    pub id: String,
    #[serde(rename = "current_time")]
    pub currentTime: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCurrentTimeReminderParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCall {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub input: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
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
pub struct GenResponsesResponseCustomToolCallInputDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallInputDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCallInputDoneEvent {
    pub input: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallInputDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCallItem {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub input: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallItemTypeLiteral,
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    pub status: GenResponsesResponseCustomToolCallItemStatusLiteral,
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
pub struct GenResponsesResponseCustomToolCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: GenResponsesResponseCustomToolCallOutputOutputUnion,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCallOutputItem {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: GenResponsesResponseCustomToolCallOutputItemOutputUnion,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallOutputItemTypeLiteral,
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    pub status: GenResponsesResponseCustomToolCallOutputItemStatusLiteral,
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
pub struct GenResponsesResponseError {
    pub code: GenResponsesResponseErrorCodeLiteral,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub misalignment: Optional<Box<GenResponsesResponseErrorMisalignment>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseErrorEvent {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseErrorEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseErrorMisalignment {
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
pub struct GenResponsesResponseFailedEvent {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFailedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFileSearchCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFileSearchCallCompletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFileSearchCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFileSearchCallInProgressEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFileSearchCallSearchingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFileSearchCallSearchingEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFileSearchToolCall {
    pub id: String,
    pub queries: Vec<String>,
    pub status: GenResponsesResponseFileSearchToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFileSearchToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Box<GenResponsesResponseFileSearchToolCallResult>>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFileSearchToolCallResult {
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
pub struct GenResponsesResponseFunctionCallArgumentsDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionCallArgumentsDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionCallArgumentsDoneEvent {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionCallArgumentsDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionShellCallOutputContent {
    pub outcome: Value,
    pub stderr: String,
    pub stdout: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionShellToolCall {
    pub id: String,
    pub action: Box<GenResponsesResponseFunctionShellToolCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Option<Value>>,
    pub status: GenResponsesResponseFunctionShellToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellToolCallTypeLiteral,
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
pub struct GenResponsesResponseFunctionShellToolCallAction {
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
pub struct GenResponsesResponseFunctionShellToolCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    pub output: Vec<Box<GenResponsesResponseFunctionShellToolCallOutputOutput>>,
    pub status: GenResponsesResponseFunctionShellToolCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellToolCallOutputTypeLiteral,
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
pub struct GenResponsesResponseFunctionShellToolCallOutputOutput {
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
pub struct GenResponsesResponseFunctionToolCall {
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseFunctionToolCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionToolCallCallerProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionToolCallItem {
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionToolCallItemTypeLiteral,
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenResponsesResponseFunctionToolCallItemCallerValueUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    pub status: GenResponsesResponseFunctionToolCallItemStatusLiteral,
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
pub struct GenResponsesResponseFunctionToolCallOutputItem {
    pub id: String,
    pub output: GenResponsesResponseFunctionToolCallOutputItemOutputUnion,
    pub status: GenResponsesResponseFunctionToolCallOutputItemStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionToolCallOutputItemTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenResponsesResponseFunctionToolCallOutputItemCallerValueUnion>>,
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
pub struct GenResponsesResponseFunctionToolCallOutputItemCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionToolCallOutputItemCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionToolCallOutputItemCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionToolCallOutputItemCallerProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionWebSearch {
    pub id: String,
    pub action: GenResponsesResponseFunctionWebSearchActionUnion,
    pub status: GenResponsesResponseFunctionWebSearchStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionWebSearchTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionWebSearchActionFind {
    pub pattern: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionWebSearchActionFindTypeLiteral,
    pub url: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionWebSearchActionOpenPage {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionWebSearchActionOpenPageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionWebSearchActionSearch {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionWebSearchActionSearchTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub queries: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub query: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub sources: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseHostedVideoReference {
    pub execution: GenResponsesResponseHostedVideoReferenceExecutionLiteral,
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseHostedVideoReferenceTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenResponsesResponseHostedVideoReferencePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseHostedVideoReferencePromptCacheBreakpoint {
    pub mode: GenResponsesResponseHostedVideoReferencePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseImage {
    #[serde(rename = "context_compression")]
    pub contextCompression: GenResponsesResponseImageContextCompressionLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseImageGenCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseImageGenCallCompletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseImageGenCallGeneratingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseImageGenCallGeneratingEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseImageGenCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseImageGenCallInProgressEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseImageGenCallPartialImageEvent {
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
    pub wireType: GenResponsesResponseImageGenCallPartialImageEventTypeLiteral,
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
pub struct GenResponsesResponseInProgressEvent {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInProgressEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseIncompleteDetails {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<GenResponsesResponseIncompleteDetailsReasonLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseIncompleteEvent {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseIncompleteEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudio {
    #[serde(rename = "input_audio")]
    pub inputAudio: Box<GenResponsesResponseInputAudioInputAudio>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputAudioTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudioFile {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputAudioFileTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenResponsesResponseInputAudioFilePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudioFilePromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputAudioFilePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputAudioFilePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudioFormatEncodedAudioFormatParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputAudioFormatEncodedAudioFormatParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudioFormatRawAudioFormatParam {
    #[serde(rename = "sample_rate")]
    pub sampleRate: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputAudioFormatRawAudioFormatParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudioInputAudio {
    pub data: String,
    pub format: GenResponsesResponseInputAudioInputAudioFormatLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudioURL {
    #[serde(rename = "audio_url")]
    pub audioUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputAudioURLTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenResponsesResponseInputAudioUrlPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputAudioUrlPromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputAudioUrlPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputAudioUrlPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputFile {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputFileTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenResponsesResponseInputFileDetailLiteral>,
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
    pub promptCacheBreakpoint: Optional<Box<GenResponsesResponseInputFilePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputFileContent {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputFileContentTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenResponsesResponseInputFileContentDetailLiteral>,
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
        Optional<Box<GenResponsesResponseInputFileContentPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputFileContentPromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputFileContentPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputFileContentPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputFilePromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputFilePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputFilePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputImage {
    pub detail: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputImageTypeLiteral,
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
    pub promptCacheBreakpoint: Optional<Box<GenResponsesResponseInputImagePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputImageContent {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputImageContentTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenResponsesResponseInputImageContentDetailLiteral>,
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
        Optional<Box<GenResponsesResponseInputImageContentPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputImageContentPromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputImageContentPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputImageContentPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputImagePromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputImagePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputImagePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemAdditionalTools {
    pub role: GenResponsesResponseInputItemAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemAdditionalToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemApplyPatchCall {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub operation: Value,
    pub status: GenResponsesResponseInputItemApplyPatchCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemApplyPatchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemApplyPatchCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseInputItemApplyPatchCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemApplyPatchCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemCompactionTrigger {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemCompactionTriggerTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemComputerCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Box<GenResponsesResponseComputerToolCallOutputScreenshot>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemComputerCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledged_safety_checks"
    )]
    pub acknowledgedSafetyChecks:
        Optional<Vec<Box<GenResponsesResponseInputItemComputerCallOutputAcknowledgedSafetyCheck>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseInputItemComputerCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemComputerCallOutputAcknowledgedSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemFunctionCallOutput {
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemFunctionCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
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
    pub status: Optional<GenResponsesResponseInputItemFunctionCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemImageGenerationCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub result: Optional<String>,
    pub status: GenResponsesResponseInputItemImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenResponsesResponseInputItemImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenResponsesResponseInputItemImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenResponsesResponseInputItemImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenResponsesResponseInputItemImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenResponsesResponseInputItemImageGenerationCallQualityLiteral>,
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
    pub svgUsage: Optional<Box<GenResponsesResponseInputItemImageGenerationCallSvgUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemImageGenerationCallError {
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
        Optional<Box<GenResponsesResponseInputItemImageGenerationCallErrorModerationDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage: GenResponsesResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemImageGenerationCallSvgUsage {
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
pub struct GenResponsesResponseInputItemItemReference {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesResponseInputItemItemReferenceTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemLocalShellCall {
    pub id: String,
    pub action: Box<GenResponsesResponseInputItemLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseInputItemLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemLocalShellCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemLocalShellCallActionTypeLiteral,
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
pub struct GenResponsesResponseInputItemLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseInputItemLocalShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemMcpApprovalRequestTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemMcpApprovalResponse {
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemMcpCallTypeLiteral,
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
    pub status: Optional<GenResponsesResponseInputItemMcpCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenResponsesResponseInputItemMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemMcpListToolsTool {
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
pub struct GenResponsesResponseInputItemMessage {
    pub content: Vec<Value>,
    pub role: GenResponsesResponseInputItemMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseInputItemMessageStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesResponseInputItemMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenResponsesResponseInputItemProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemProgramOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParam {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status:
        Optional<GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemShellCall {
    pub action: Box<GenResponsesResponseInputItemShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseInputItemShellCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemShellCallAction {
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
pub struct GenResponsesResponseInputItemShellCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenResponsesResponseFunctionShellCallOutputContent>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseInputItemShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputItemToolSearchCall {
    pub arguments: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputItemToolSearchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenResponsesResponseInputItemToolSearchCallExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseInputItemToolSearchCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputMessageItem {
    pub id: String,
    pub content: Vec<Value>,
    pub role: GenResponsesResponseInputMessageItemRoleLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputMessageItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseInputMessageItemStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputTextTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenResponsesResponseInputTextPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputTextContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputTextContentTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenResponsesResponseInputTextContentPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputTextContentPromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputTextContentPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputTextContentPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputTextPromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputTextPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputTextPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputTransformation {
    pub id: String,
    pub action: GenResponsesResponseInputTransformationActionLiteral,
    pub reason: GenResponsesResponseInputTransformationReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputTransformationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemAdditionalTools {
    pub id: String,
    pub role: GenResponsesResponseItemAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemAdditionalToolsTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemImageGenerationCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub result: Optional<String>,
    pub status: GenResponsesResponseItemImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenResponsesResponseItemImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenResponsesResponseItemImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenResponsesResponseItemImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenResponsesResponseItemImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenResponsesResponseItemImageGenerationCallQualityLiteral>,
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
    pub svgUsage: Optional<Box<GenResponsesResponseItemImageGenerationCallSvgUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemImageGenerationCallError {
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
        Optional<Box<GenResponsesResponseItemImageGenerationCallErrorModerationDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage:
        GenResponsesResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemImageGenerationCallSvgUsage {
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
pub struct GenResponsesResponseItemList {
    pub data: Vec<Value>,
    #[serde(rename = "first_id")]
    pub firstId: String,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(rename = "last_id")]
    pub lastId: String,
    pub object: GenResponsesResponseItemListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemLocalShellCall {
    pub id: String,
    pub action: Box<GenResponsesResponseItemLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseItemLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemLocalShellCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemLocalShellCallActionTypeLiteral,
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
pub struct GenResponsesResponseItemLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseItemLocalShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemMcpApprovalRequestTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemMcpApprovalResponse {
    pub id: String,
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemMcpCallTypeLiteral,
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
    pub status: Optional<GenResponsesResponseItemMcpCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenResponsesResponseItemMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemMcpListToolsTool {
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
pub struct GenResponsesResponseItemProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseItemProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenResponsesResponseItemProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseItemProgramOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseLocalEnvironment {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseLocalEnvironmentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpCallArgumentsDeltaEvent {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpCallArgumentsDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpCallArgumentsDoneEvent {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpCallArgumentsDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpCallCompletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpCallFailedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpCallFailedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpCallInProgressEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpListToolsCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpListToolsCompletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpListToolsFailedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpListToolsFailedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMcpListToolsInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseMcpListToolsInProgressEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseMediaUserMessage {
    pub content: Vec<Value>,
    pub role: GenResponsesResponseMediaUserMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesResponseMediaUserMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseModeration {
    pub input: Value,
    pub output: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemAddedEvent {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemAdditionalTools {
    pub id: String,
    pub role: GenResponsesResponseOutputItemAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemAdditionalToolsTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemDoneEvent {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemImageGenerationCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub result: Optional<String>,
    pub status: GenResponsesResponseOutputItemImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenResponsesResponseOutputItemImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenResponsesResponseOutputItemImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenResponsesResponseOutputItemImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat:
        Optional<GenResponsesResponseOutputItemImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenResponsesResponseOutputItemImageGenerationCallQualityLiteral>,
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
    pub svgUsage: Optional<Box<GenResponsesResponseOutputItemImageGenerationCallSvgUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemImageGenerationCallError {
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
        Optional<Box<GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage: GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemImageGenerationCallSvgUsage {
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
pub struct GenResponsesResponseOutputItemLocalShellCall {
    pub id: String,
    pub action: Box<GenResponsesResponseOutputItemLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseOutputItemLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemLocalShellCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemLocalShellCallActionTypeLiteral,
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
pub struct GenResponsesResponseOutputItemLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseOutputItemLocalShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemMcpApprovalRequestTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemMcpApprovalResponse {
    pub id: String,
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemMcpCallTypeLiteral,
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
    pub status: Optional<GenResponsesResponseOutputItemMcpCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenResponsesResponseOutputItemMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemMcpListToolsTool {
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
pub struct GenResponsesResponseOutputItemProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputItemProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenResponsesResponseOutputItemProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputItemProgramOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputMessage {
    pub id: String,
    pub content: Vec<Value>,
    pub role: GenResponsesResponseOutputMessageRoleLiteral,
    pub status: GenResponsesResponseOutputMessageStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenResponsesResponseOutputMessagePhaseLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputRefusal {
    pub refusal: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputRefusalTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputText {
    pub annotations: Vec<Value>,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputTextTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Vec<Box<GenResponsesResponseOutputTextLogprob>>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputTextAnnotationAddedEvent {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotation:
        Optional<Option<GenResponsesResponseOutputTextAnnotationAddedEventAnnotationValueUnion>>,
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
    pub wireType: GenResponsesResponseOutputTextAnnotationAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation {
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
    pub wireType: GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitation {
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub filename: String,
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePath {
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitation {
    #[serde(rename = "end_index")]
    pub endIndex: i64,
    #[serde(rename = "start_index")]
    pub startIndex: i64,
    pub title: String,
    #[serde(rename = "type")]
    pub wireType:
        GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral,
    pub url: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseOutputTextLogprob {
    pub token: String,
    pub bytes: Vec<i64>,
    pub logprob: f64,
    #[serde(rename = "top_logprobs")]
    pub topLogprobs: Vec<Value>,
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
pub struct GenResponsesResponsePromptCacheOptions {
    pub mode: GenResponsesResponsePromptCacheOptionsModeLiteral,
    pub ttl: GenResponsesResponsePromptCacheOptionsTtlLiteral,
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
pub struct GenResponsesResponseQueuedEvent {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseQueuedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningDeadline {
    pub id: String,
    pub deadline: String,
    pub reason: GenResponsesResponseReasoningDeadlineReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningDeadlineTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningDeadlineParam {
    pub id: String,
    pub deadline: String,
    pub reason: GenResponsesResponseReasoningDeadlineParamReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningDeadlineParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningItem {
    pub id: String,
    pub summary: Vec<Box<GenResponsesResponseReasoningItemSummary>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<Vec<Box<GenResponsesResponseReasoningItemContent>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "encrypted_content"
    )]
    pub encryptedContent: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseReasoningItemStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningItemContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningItemContentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningItemSummary {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningItemSummaryTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningSummaryPartAddedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenResponsesResponseReasoningSummaryPartAddedEventPart>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningSummaryPartAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningSummaryPartAddedEventPart {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningSummaryPartAddedEventPartTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningSummaryPartDoneEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenResponsesResponseReasoningSummaryPartDoneEventPart>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningSummaryPartDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseReasoningSummaryPartDoneEventStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningSummaryPartDoneEventPart {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningSummaryPartDoneEventPartTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningSummaryTextDeltaEvent {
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
    pub wireType: GenResponsesResponseReasoningSummaryTextDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningSummaryTextDoneEvent {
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
    pub wireType: GenResponsesResponseReasoningSummaryTextDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningTextDeltaEvent {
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
    pub wireType: GenResponsesResponseReasoningTextDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReasoningTextDoneEvent {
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
    pub wireType: GenResponsesResponseReasoningTextDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseRefusalDeltaEvent {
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
    pub wireType: GenResponsesResponseRefusalDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseRefusalDoneEvent {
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
    pub wireType: GenResponsesResponseRefusalDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReturnedInputAudio {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReturnedInputAudioTypeLiteral,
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
    pub format: Optional<Box<GenResponsesResponseReturnedInputAudioFormat>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenResponsesResponseReturnedInputAudioPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReturnedInputAudioFormat {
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
pub struct GenResponsesResponseReturnedInputAudioPromptCacheBreakpoint {
    pub mode: GenResponsesResponseReturnedInputAudioPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseReturnedVideoReference {
    pub execution: GenResponsesResponseReturnedVideoReferenceExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReturnedVideoReferenceTypeLiteral,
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
        Optional<Box<GenResponsesResponseReturnedVideoReferencePromptCacheBreakpoint>>,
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
pub struct GenResponsesResponseReturnedVideoReferencePromptCacheBreakpoint {
    pub mode: GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseShellCallCommandAddedEvent {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseShellCallCommandAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseShellCallCommandDeltaEvent {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    pub delta: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseShellCallCommandDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseShellCallCommandDoneEvent {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseShellCallCommandDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseShellCallOutputContentDeltaEvent {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    pub delta: Box<GenResponsesResponseShellCallOutputContentDeltaEventDelta>,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseShellCallOutputContentDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseShellCallOutputContentDeltaEventDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stderr: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stdout: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseShellCallOutputContentDoneEvent {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub output: Vec<Box<GenResponsesResponseShellCallOutputContentDoneEventOutput>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseShellCallOutputContentDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseShellCallOutputContentDoneEventOutput {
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
pub struct GenResponsesResponseSteerAcceptedEvent {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub steer: Box<GenResponsesResponseSteerAcceptedEventSteer>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerAcceptedEventTypeLiteral,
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
pub struct GenResponsesResponseSteerAcceptedEventSteer {
    pub id: String,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerEvent {
    pub input: GenResponsesResponseSteerEventInputUnion,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerFailedEvent {
    pub error: Box<GenResponsesResponseSteerFailedEventError>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub steer: Box<GenResponsesResponseSteerFailedEventSteer>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerFailedEventTypeLiteral,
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
pub struct GenResponsesResponseSteerFailedEventError {
    pub code: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerFailedEventErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerFailedEventSteer {
    pub input: GenResponsesResponseSteerFailedEventSteerInputUnion,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerPendingEvent {
    pub reason: String,
    #[serde(rename = "required_input")]
    pub requiredInput: Vec<Value>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub steer: Box<GenResponsesResponseSteerPendingEventSteer>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerPendingEventTypeLiteral,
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
pub struct GenResponsesResponseSteerPendingEventSteer {
    pub id: String,
    #[serde(rename = "previous_response_id")]
    pub previousResponseId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerRequiredInputApplyPatchCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerRequiredInputComputerCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerRequiredInputComputerCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerRequiredInputCustomToolCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerRequiredInputCustomToolCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerRequiredInputFunctionCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerRequiredInputFunctionCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerRequiredInputMcpApprovalResponse {
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerRequiredInputMcpApprovalResponseTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerRequiredInputShellCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerRequiredInputShellCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerRequiredInputToolSearchOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenResponsesResponseSteerRequiredInputToolSearchOutputExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerRequiredInputToolSearchOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseTextConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenResponsesResponseTextConfigVerbosityLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseTextDeltaEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub logprobs: Vec<Box<GenResponsesResponseTextDeltaEventLogprob>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseTextDeltaEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseTextDeltaEventLogprob {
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
pub struct GenResponsesResponseTextDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "item_id")]
    pub itemId: String,
    pub logprobs: Vec<Box<GenResponsesResponseTextDoneEventLogprob>>,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseTextDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseTextDoneEventLogprob {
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
pub struct GenResponsesResponseToolAudio {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseToolAudioTypeLiteral,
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
    pub format: Optional<Box<GenResponsesResponseToolAudioFormat>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenResponsesResponseToolAudioPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolAudioFormat {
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
pub struct GenResponsesResponseToolAudioPromptCacheBreakpoint {
    pub mode: GenResponsesResponseToolAudioPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseToolAudioPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolSearchCall {
    pub id: String,
    pub arguments: Value,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    pub execution: GenResponsesResponseToolSearchCallExecutionLiteral,
    pub status: GenResponsesResponseToolSearchCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseToolSearchCallTypeLiteral,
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
pub struct GenResponsesResponseToolSearchOutputItem {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    pub execution: GenResponsesResponseToolSearchOutputItemExecutionLiteral,
    pub status: GenResponsesResponseToolSearchOutputItemStatusLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseToolSearchOutputItemTypeLiteral,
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
pub struct GenResponsesResponseToolSearchOutputItemParam {
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseToolSearchOutputItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenResponsesResponseToolSearchOutputItemParamExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseToolSearchOutputItemParamStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolUsage {
    #[serde(rename = "image_gen")]
    pub imageGen: Box<GenResponsesResponseToolUsageImageGen>,
    #[serde(rename = "web_search")]
    pub webSearch: Box<GenResponsesResponseToolUsageWebSearch>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolUsageImageGen {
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
pub struct GenResponsesResponseToolUsageWebSearch {
    #[serde(rename = "num_requests")]
    pub numRequests: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenResponsesResponseUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "output_tokens_details")]
    pub outputTokensDetails: Box<GenResponsesResponseUsageOutputTokensDetails>,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseUsageInputTokensDetails {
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
pub struct GenResponsesResponseUsageOutputTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoFrameOptions {
    pub fps: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub crop: Optional<Box<GenResponsesResponseVideoFrameOptionsCrop>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<Box<GenResponsesResponseVideoFrameOptionsSize>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoFrameOptionsCrop {
    pub height: i64,
    pub width: i64,
    pub x: i64,
    pub y: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoFrameOptionsSize {
    pub height: i64,
    pub width: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMedia {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenResponsesResponseVideoMediaAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Vec<Box<GenResponsesResponseVideoMediaFrame>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenResponsesResponseVideoMediaPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMediaAudio {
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
pub struct GenResponsesResponseVideoMediaFrame {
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
pub struct GenResponsesResponseVideoMediaInput {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenResponsesResponseVideoMediaInputAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Vec<Box<GenResponsesResponseVideoMediaInputFrame>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenResponsesResponseVideoMediaInputPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMediaInputAudio {
    #[serde(rename = "audio_url")]
    pub audioUrl: String,
    #[serde(rename = "start_seconds")]
    pub startSeconds: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMediaInputFrame {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "timestamp_seconds")]
    pub timestampSeconds: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMediaInputPromptCacheBreakpoint {
    pub mode: GenResponsesResponseVideoMediaInputPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseVideoMediaInputPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMediaPromptCacheBreakpoint {
    pub mode: GenResponsesResponseVideoMediaPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseVideoMediaPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMetadata {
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
pub struct GenResponsesResponseVideoMetadataCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenResponsesResponseVideoMetadataCallExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoMetadataCallTypeLiteral,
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
pub struct GenResponsesResponseVideoMetadataCallInput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenResponsesResponseVideoMetadataCallInputExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoMetadataCallInputTypeLiteral,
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
pub struct GenResponsesResponseVideoMetadataCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenResponsesResponseVideoMetadataCallOutputExecutionLiteral,
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoMetadataCallOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMetadataCallOutputInput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoMetadataCallOutputInputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenResponsesResponseVideoMetadataCallOutputInputExecutionLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoMetadataInput {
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
pub struct GenResponsesResponseVideoReadCall {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseVideoReadCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoReadCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compression: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "end_seconds"
    )]
    pub endSeconds: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenResponsesResponseVideoReadCallExecutionLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Box<GenResponsesResponseVideoFrameOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub modalities: Optional<Vec<GenResponsesResponseVideoReadCallModalitiesItemLiteral>>,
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
pub struct GenResponsesResponseVideoReadCallInput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "end_seconds")]
    pub endSeconds: f64,
    pub execution: GenResponsesResponseVideoReadCallInputExecutionLiteral,
    pub modalities: Vec<GenResponsesResponseVideoReadCallInputModalitiesItemLiteral>,
    #[serde(rename = "start_seconds")]
    pub startSeconds: f64,
    pub status: GenResponsesResponseVideoReadCallInputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoReadCallInputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compression: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub frames: Optional<Box<GenResponsesResponseVideoFrameOptions>>,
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
pub struct GenResponsesResponseVideoReadCallOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenResponsesResponseVideoReadCallOutputExecutionLiteral,
    pub status: GenResponsesResponseVideoReadCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoReadCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseVideoReadCallOutputInput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub execution: GenResponsesResponseVideoReadCallOutputInputExecutionLiteral,
    pub output: Value,
    pub status: GenResponsesResponseVideoReadCallOutputInputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoReadCallOutputInputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseWebSearchCallCompletedEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseWebSearchCallCompletedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseWebSearchCallInProgressEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseWebSearchCallInProgressEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseWebSearchCallSearchingEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseWebSearchCallSearchingEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenSharedReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental: Optional<Box<GenSharedReasoningExperimental>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "generate_summary"
    )]
    pub generateSummary: Optional<GenSharedReasoningGenerateSummaryLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenSharedReasoningSummaryLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedReasoningExperimental {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub persistent: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicResponsesResponseIncludable = PublicResponsesResponseIncludableLiteral;
pub type PublicResponsesResponseInput = Vec<Value>;
pub type PublicResponsesResponseInputAudioContent = PublicResponsesResponseInputAudioContentUnion;
pub type PublicResponsesResponseInputAudioFormat = PublicResponsesResponseInputAudioFormatUnion;
pub type PublicResponsesResponseInputContent = PublicResponsesResponseInputContentUnion;
pub type PublicResponsesResponseInputItem = PublicResponsesResponseInputItemUnion;
pub type PublicResponsesResponseInputMessageContentList = Vec<Value>;
pub type PublicResponsesResponseItem = PublicResponsesResponseItemUnion;
pub type PublicResponsesResponseOutputItem = PublicResponsesResponseOutputItemUnion;
pub type PublicResponsesResponseReturnedInputContent =
    PublicResponsesResponseReturnedInputContentUnion;
pub type PublicResponsesResponseStatus = PublicResponsesResponseStatusLiteral;
pub type PublicResponsesResponseSteerErrorCode = String;
pub type PublicResponsesResponseSteerInput = PublicResponsesResponseSteerInputUnion;
pub type PublicResponsesResponseSteerInputContent = PublicResponsesResponseSteerInputContentUnion;
pub type PublicResponsesResponseSteerPendingReason = String;
pub type PublicResponsesResponseSteerRequiredInput = PublicResponsesResponseSteerRequiredInputUnion;
pub type PublicResponsesResponseStreamEvent = PublicResponsesResponseStreamEventUnion;
pub type PublicResponsesResponseUserInputContent = PublicResponsesResponseUserInputContentUnion;
impl std::fmt::Debug for GenResponsesEasyInputMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesEasyInputMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesEasyInputMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesEasyInputMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAccessPrograms {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAccessPrograms { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAccessProgramsCyberLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioTranscriptDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioTranscriptDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioTranscriptDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioTranscriptDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioTranscriptDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioTranscriptDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAudioTranscriptDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAudioTranscriptDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClientVideoReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClientVideoReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClientVideoReferenceExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClientVideoReferenceExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClientVideoReferencePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClientVideoReferencePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClientVideoReferencePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseClientVideoReferencePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseClientVideoReferencePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseClientVideoReferencePromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseClientVideoReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClientVideoReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallOutputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallOutputParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallOutputParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallOutputParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallCodeDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallCodeDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallCodeDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallCodeDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallCodeDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallCodeDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallCodeDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallCodeDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallInterpretingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallInterpretingEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterCallInterpretingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterCallInterpretingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactionCompactingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionCompactingEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactionCompactingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionCompactingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactionItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactionItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItemParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactionItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactionItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputItemAcknowledgedSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseComputerToolCallOutputItemAcknowledgedSafetyCheck { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputScreenshot {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputScreenshot { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputScreenshotTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputScreenshotTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallPendingSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallPendingSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamReasoning { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemReasoning { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConversation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConversation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCurrentTimeReminder {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCurrentTimeReminder { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCurrentTimeReminderParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCurrentTimeReminderParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCurrentTimeReminderParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCurrentTimeReminderParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCurrentTimeReminderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCurrentTimeReminderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallInputDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallInputDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallInputDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallInputDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallInputDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallInputDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallInputDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallInputDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputItemOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputItemOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseErrorEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseErrorEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseErrorEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseErrorEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseErrorMisalignment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseErrorMisalignment { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchCallSearchingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchCallSearchingEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchCallSearchingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchCallSearchingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCallResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCallResult { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionCallArgumentsDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionCallArgumentsDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionCallArgumentsDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionCallArgumentsDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionCallArgumentsDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionCallArgumentsDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionCallArgumentsDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionCallArgumentsDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellCallOutputContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellCallOutputContent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallAction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutputOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallItemCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallOutputItemCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseFunctionToolCallOutputItemCallerDirectTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallOutputItemCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseFunctionToolCallOutputItemCallerProgramTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallOutputItemCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallOutputItemOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchActionFind {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchActionFind { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchActionFindTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchActionFindTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchActionOpenPage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchActionOpenPage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchActionOpenPageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchActionOpenPageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchActionSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchActionSearch { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchActionSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchActionSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchActionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchActionUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseHostedVideoReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseHostedVideoReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseHostedVideoReferenceExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseHostedVideoReferenceExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseHostedVideoReferencePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseHostedVideoReferencePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseHostedVideoReferencePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseHostedVideoReferencePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseHostedVideoReferencePromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseHostedVideoReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseHostedVideoReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageContextCompressionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageContextCompressionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallGeneratingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallGeneratingEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallGeneratingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallGeneratingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallPartialImageEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallPartialImageEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageGenCallPartialImageEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageGenCallPartialImageEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseIncompleteDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseIncompleteDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseIncompleteDetailsReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseIncompleteDetailsReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseIncompleteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseIncompleteEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseIncompleteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseIncompleteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudio { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFile { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFilePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFilePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFilePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFilePromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFilePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFilePromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFormatEncodedAudioFormatParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFormatEncodedAudioFormatParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFormatEncodedAudioFormatParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseInputAudioFormatEncodedAudioFormatParamTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFormatRawAudioFormatParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFormatRawAudioFormatParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioFormatRawAudioFormatParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioFormatRawAudioFormatParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioInputAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioInputAudio { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioInputAudioFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioInputAudioFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioURL {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioURL { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioURLTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioURLTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioUrlPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioUrlPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioUrlPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioUrlPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputAudioUrlPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputAudioUrlPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFile { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileContent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileContentDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileContentDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileContentPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileContentPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileContentPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileContentPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileContentPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileContentPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFilePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFilePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFilePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFilePromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFilePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFilePromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImageContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageContent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImageContentDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageContentDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImageContentPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageContentPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImageContentPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseInputImageContentPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImageContentPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageContentPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImageContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImagePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImagePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImagePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImagePromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImagePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImagePromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputImageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemApplyPatchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemApplyPatchCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemApplyPatchCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemApplyPatchCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemApplyPatchCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemApplyPatchCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemApplyPatchCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemApplyPatchCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemApplyPatchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemApplyPatchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemApplyPatchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemApplyPatchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemCompactionTrigger {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemCompactionTrigger { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemCompactionTriggerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemCompactionTriggerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemComputerCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemComputerCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemComputerCallOutputAcknowledgedSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseInputItemComputerCallOutputAcknowledgedSafetyCheck { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemComputerCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemComputerCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemComputerCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemComputerCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemFunctionCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemFunctionCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemFunctionCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallErrorModerationDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseInputItemImageGenerationCallErrorModerationDetails { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemImageGenerationCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemItemReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemItemReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemItemReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemItemReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCallActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMessage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParam { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseInputItemResponsesCustomToolCallOutputItemParamTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemShellCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemToolSearchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemToolSearchCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemToolSearchCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemToolSearchCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemToolSearchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemToolSearchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputItemToolSearchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputItemToolSearchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputMessageItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputMessageItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputMessageItemRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputMessageItemRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputMessageItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputMessageItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputMessageItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputMessageItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextContent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextContentPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextContentPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextContentPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextContentPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextContentPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextContentPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTransformation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTransformation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTransformationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTransformationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTransformationReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTransformationReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTransformationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTransformationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInstructionsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInstructionsUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallErrorModerationDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallErrorModerationDetails { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemImageGenerationCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemList { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCallActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseItemProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseItemProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseLocalEnvironment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseLocalEnvironment { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseLocalEnvironmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseLocalEnvironmentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallArgumentsDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallArgumentsDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallArgumentsDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallArgumentsDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallArgumentsDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallArgumentsDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallArgumentsDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallArgumentsDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpListToolsCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpListToolsCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpListToolsCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpListToolsCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpListToolsFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpListToolsFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpListToolsFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpListToolsFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpListToolsInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpListToolsInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMcpListToolsInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMcpListToolsInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMediaUserMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMediaUserMessage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMediaUserMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMediaUserMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseMediaUserMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseMediaUserMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseModelArm2Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseModelArm2Literal { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseModeration { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetails { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenResponsesResponseOutputItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")} }
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemImageGenerationCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCallActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputItemProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputItemProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputRefusal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputRefusal { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputRefusalTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputRefusalTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextAnnotationAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEvent { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitation { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEventAnnotationContainerFileCitationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitation { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFileCitationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePath {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePath { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEventAnnotationFilePathTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitation { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEventAnnotationURLCitationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextAnnotationAddedEventAnnotationValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseOutputTextAnnotationAddedEventAnnotationValueUnion { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextAnnotationAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextAnnotationAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextLogprob { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePrompt {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePrompt { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheOptionsModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheOptionsModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheRetentionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheRetentionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseQueuedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseQueuedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseQueuedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseQueuedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadline {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadline { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineParamReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineParamReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemContent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemSummary {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemSummary { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemSummaryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemSummaryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartAddedEventPart {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartAddedEventPart { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartAddedEventPartTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartAddedEventPartTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartDoneEventPart {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartDoneEventPart { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartDoneEventPartTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartDoneEventPartTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartDoneEventStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartDoneEventStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningSummaryTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningSummaryTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseRefusalDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseRefusalDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseRefusalDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseRefusalDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseRefusalDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseRefusalDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseRefusalDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseRefusalDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedInputAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedInputAudio { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedInputAudioFormat {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedInputAudioFormat { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedInputAudioPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedInputAudioPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedInputAudioPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseReturnedInputAudioPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseReturnedInputAudioPromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedInputAudioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedInputAudioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedVideoReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedVideoReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedVideoReferenceExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedVideoReferenceExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedVideoReferencePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedVideoReferencePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseReturnedVideoReferencePromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseReturnedVideoReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReturnedVideoReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseServiceTierValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseServiceTierValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallCommandAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallCommandAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallCommandAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallCommandAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallCommandDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallCommandDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallCommandDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallCommandDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallCommandDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallCommandDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallCommandDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallCommandDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDeltaEventDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDeltaEventDelta { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDoneEventOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDoneEventOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerAcceptedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerAcceptedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerAcceptedEventSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerAcceptedEventSteer { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerAcceptedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerAcceptedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerEventInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerEventInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerFailedEventError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerFailedEventError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerFailedEventErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerFailedEventErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerFailedEventSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerFailedEventSteer { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerFailedEventSteerInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerFailedEventSteerInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerPendingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerPendingEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerPendingEventSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerPendingEventSteer { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerPendingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerPendingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputApplyPatchCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputApplyPatchCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseSteerRequiredInputApplyPatchCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputComputerCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputComputerCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputComputerCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputComputerCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputCustomToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputCustomToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseSteerRequiredInputCustomToolCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputFunctionCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputToolSearchOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputToolSearchOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputToolSearchOutputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseSteerRequiredInputToolSearchOutputExecutionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseSteerRequiredInputToolSearchOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseSteerRequiredInputToolSearchOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextConfig { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextConfigVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextConfigVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextDeltaEventLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDeltaEventLogprob { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextDoneEventLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDoneEventLogprob { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolAudio { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolAudioFormat {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolAudioFormat { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolAudioPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolAudioPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolAudioPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolAudioPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolAudioPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolAudioPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolAudioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolAudioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParamExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParamExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolUsage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolUsageImageGen {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolUsageImageGen { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolUsageWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolUsageWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTruncationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTruncationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseUsage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseUsageInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseUsageInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseUsageOutputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseUsageOutputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoFrameOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoFrameOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoFrameOptionsCrop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoFrameOptionsCrop { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoFrameOptionsSize {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoFrameOptionsSize { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMedia {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMedia { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaAudio { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaFrame {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaFrame { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaInput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaInputAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaInputAudio { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaInputFrame {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaInputFrame { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaInputPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaInputPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaInputPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaInputPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaInputPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaInputPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMediaPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMediaPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadata {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadata { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallInput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallOutputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallOutputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallOutputInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallOutputInput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallOutputInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallOutputInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallOutputInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallOutputInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoMetadataInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoMetadataInput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallInput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallInputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallInputModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallInputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallInputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutputInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutputInput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutputInputExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutputInputExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutputInputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutputInputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutputInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutputInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebSearchCallCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebSearchCallCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebSearchCallCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebSearchCallCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebSearchCallInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebSearchCallInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebSearchCallInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebSearchCallInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebSearchCallSearchingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebSearchCallSearchingEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebSearchCallSearchingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebSearchCallSearchingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoning { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoningContextLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningContextLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoningGenerateSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningGenerateSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseIncludableLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseIncludableLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseInputAudioContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseInputAudioContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseInputAudioFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseInputAudioFormatUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseInputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseInputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseOutputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseOutputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseReturnedInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseReturnedInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseSteerInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseSteerInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseSteerInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseSteerInputUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseSteerRequiredInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseSteerRequiredInputUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseStreamEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseStreamEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseUserInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseUserInputContentUnion { .. }")
    }
}
