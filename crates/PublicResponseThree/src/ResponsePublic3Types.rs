// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesApplyPatchToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesApplyPatchToolTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesClockToolTypeLiteral {
    #[serde(rename = "clock")]
    Clock,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerToolTypeLiteral {
    #[serde(rename = "computer")]
    Computer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerUsePreviewToolEnvironmentLiteral {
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
pub enum GenResponsesComputerUsePreviewToolTypeLiteral {
    #[serde(rename = "computer_use_preview")]
    ComputerUsePreview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCustomToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCustomToolReferenceTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCustomToolTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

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
pub enum GenResponsesFileSearchToolRankingOptionsRankerLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default-2024-11-15")]
    Default20241115,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFileSearchToolTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFunctionShellToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFunctionShellToolTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFunctionToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFunctionToolReferenceTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesHostedToolReferenceTypeLiteral {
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
pub enum GenResponsesMcpToolReferenceTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesNamespaceToolReferenceTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesNamespaceToolTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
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
pub enum GenResponsesResponseClockCallOutputParamTypeLiteral {
    #[serde(rename = "clock_call_output")]
    ClockCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseClockCallParamTypeLiteral {
    #[serde(rename = "clock_call")]
    ClockCall,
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
pub enum GenResponsesResponseCompactionItemParamTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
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
pub enum GenResponsesResponseContentPartBufferAppendEventTypeLiteral {
    #[serde(rename = "content_part_buffer.append")]
    ContentPartBufferAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartBufferAppendedEventTypeLiteral {
    #[serde(rename = "content_part_buffer.appended")]
    ContentPartBufferAppended,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartBufferAudioTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartBufferCreateEventTypeLiteral {
    #[serde(rename = "content_part_buffer.create")]
    ContentPartBufferCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartBufferCreatedEventTypeLiteral {
    #[serde(rename = "content_part_buffer.created")]
    ContentPartBufferCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartBufferDeleteEventTypeLiteral {
    #[serde(rename = "content_part_buffer.delete")]
    ContentPartBufferDelete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartBufferDeletedEventTypeLiteral {
    #[serde(rename = "content_part_buffer.deleted")]
    ContentPartBufferDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCurrentTimeReminderParamTypeLiteral {
    #[serde(rename = "current_time_reminder")]
    CurrentTimeReminder,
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
pub enum GenResponsesResponseImageContextCompressionLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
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
pub enum GenResponsesResponseObjectLiteral {
    #[serde(rename = "response")]
    Response,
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
pub enum GenResponsesResponseReasoningSummaryPartDoneEventPartTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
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
pub enum GenResponsesResponseTextConfigVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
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
pub enum GenResponsesResponseTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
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
pub enum GenResponsesResponseVideoReadToolExecutionLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "server")]
    Server,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseVideoReadToolTypeLiteral {
    #[serde(rename = "video_read")]
    VideoRead,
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
pub enum GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseWebsocketUserMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseWebsocketUserMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseWebsocketUserMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreateAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral {
    #[serde(rename = "soonest")]
    Soonest,
    #[serde(rename = "2h")]
    Value2h,
    #[serde(rename = "8h")]
    Value8h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreateImageContextCompressionLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreatePromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreateTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesClientEventResponseCreateTypeLiteral {
    #[serde(rename = "response.create")]
    ResponseCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseAudioTranscriptWsDeltaTypeLiteral {
    #[serde(rename = "response.audio.transcript.delta")]
    ResponseAudioTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseAudioTranscriptWsDoneTypeLiteral {
    #[serde(rename = "response.audio.transcript.done")]
    ResponseAudioTranscriptDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseAudioWsDeltaTypeLiteral {
    #[serde(rename = "response.audio.delta")]
    ResponseAudioDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseAudioWsDoneTypeLiteral {
    #[serde(rename = "response.audio.done")]
    ResponseAudioDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDeltaTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.delta")]
    ResponseCodeInterpreterCallCodeDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDoneTypeLiteral {
    #[serde(rename = "response.code_interpreter_call_code.done")]
    ResponseCodeInterpreterCallCodeDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgressTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.in_progress")]
    ResponseCodeInterpreterCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompletedTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.completed")]
    ResponseCodeInterpreterCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpretingTypeLiteral {
    #[serde(rename = "response.code_interpreter_call.interpreting")]
    ResponseCodeInterpreterCallInterpreting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCompactionWsCompactingTypeLiteral {
    #[serde(rename = "response.compaction.compacting")]
    ResponseCompactionCompacting,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseContentPartWsAddedTypeLiteral {
    #[serde(rename = "response.content_part.added")]
    ResponseContentPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseContentPartWsDoneTypeLiteral {
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCustomToolCallInputWsDeltaTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.delta")]
    ResponseCustomToolCallInputDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseCustomToolCallInputWsDoneTypeLiteral {
    #[serde(rename = "response.custom_tool_call_input.done")]
    ResponseCustomToolCallInputDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseFileSearchCallInWsProgressTypeLiteral {
    #[serde(rename = "response.file_search_call.in_progress")]
    ResponseFileSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseFileSearchCallWsCompletedTypeLiteral {
    #[serde(rename = "response.file_search_call.completed")]
    ResponseFileSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseFileSearchCallWsSearchingTypeLiteral {
    #[serde(rename = "response.file_search_call.searching")]
    ResponseFileSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDeltaTypeLiteral {
    #[serde(rename = "response.function_call_arguments.delta")]
    ResponseFunctionCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDoneTypeLiteral {
    #[serde(rename = "response.function_call_arguments.done")]
    ResponseFunctionCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseImageGenCallInWsProgressTypeLiteral {
    #[serde(rename = "response.image_generation_call.in_progress")]
    ResponseImageGenerationCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseImageGenCallPartialWsImageTypeLiteral {
    #[serde(rename = "response.image_generation_call.partial_image")]
    ResponseImageGenerationCallPartialImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseImageGenCallWsCompletedTypeLiteral {
    #[serde(rename = "response.image_generation_call.completed")]
    ResponseImageGenerationCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseImageGenCallWsGeneratingTypeLiteral {
    #[serde(rename = "response.image_generation_call.generating")]
    ResponseImageGenerationCallGenerating,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseInWsProgressTypeLiteral {
    #[serde(rename = "response.in_progress")]
    ResponseInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDeltaTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.delta")]
    ResponseMcpCallArgumentsDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDoneTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.done")]
    ResponseMcpCallArgumentsDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpCallInWsProgressTypeLiteral {
    #[serde(rename = "response.mcp_call.in_progress")]
    ResponseMcpCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpCallWsCompletedTypeLiteral {
    #[serde(rename = "response.mcp_call.completed")]
    ResponseMcpCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpCallWsFailedTypeLiteral {
    #[serde(rename = "response.mcp_call.failed")]
    ResponseMcpCallFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpListToolsInWsProgressTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.in_progress")]
    ResponseMcpListToolsInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpListToolsWsCompletedTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.completed")]
    ResponseMcpListToolsCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseMcpListToolsWsFailedTypeLiteral {
    #[serde(rename = "response.mcp_list_tools.failed")]
    ResponseMcpListToolsFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseOutputItemWsAddedTypeLiteral {
    #[serde(rename = "response.output_item.added")]
    ResponseOutputItemAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseOutputItemWsDoneTypeLiteral {
    #[serde(rename = "response.output_item.done")]
    ResponseOutputItemDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAddedTypeLiteral {
    #[serde(rename = "response.output_text.annotation.added")]
    ResponseOutputTextAnnotationAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAddedTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.added")]
    ResponseReasoningSummaryPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneTypeLiteral {
    #[serde(rename = "response.reasoning_summary_part.done")]
    ResponseReasoningSummaryPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDeltaTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.delta")]
    ResponseReasoningSummaryTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDoneTypeLiteral {
    #[serde(rename = "response.reasoning_summary_text.done")]
    ResponseReasoningSummaryTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseReasoningTextWsDeltaTypeLiteral {
    #[serde(rename = "response.reasoning_text.delta")]
    ResponseReasoningTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseReasoningTextWsDoneTypeLiteral {
    #[serde(rename = "response.reasoning_text.done")]
    ResponseReasoningTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseRefusalWsDeltaTypeLiteral {
    #[serde(rename = "response.refusal.delta")]
    ResponseRefusalDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseRefusalWsDoneTypeLiteral {
    #[serde(rename = "response.refusal.done")]
    ResponseRefusalDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseShellCallCommandWsAddedTypeLiteral {
    #[serde(rename = "response.shell_call_command.added")]
    ResponseShellCallCommandAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseShellCallCommandWsDeltaTypeLiteral {
    #[serde(rename = "response.shell_call_command.delta")]
    ResponseShellCallCommandDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseShellCallCommandWsDoneTypeLiteral {
    #[serde(rename = "response.shell_call_command.done")]
    ResponseShellCallCommandDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseShellCallOutputContentWsDeltaTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.delta")]
    ResponseShellCallOutputContentDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseShellCallOutputContentWsDoneTypeLiteral {
    #[serde(rename = "response.shell_call_output_content.done")]
    ResponseShellCallOutputContentDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseTextWsDeltaTypeLiteral {
    #[serde(rename = "response.output_text.delta")]
    ResponseOutputTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseTextWsDoneTypeLiteral {
    #[serde(rename = "response.output_text.done")]
    ResponseOutputTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWebSearchCallInWsProgressTypeLiteral {
    #[serde(rename = "response.web_search_call.in_progress")]
    ResponseWebSearchCallInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWebSearchCallWsCompletedTypeLiteral {
    #[serde(rename = "response.web_search_call.completed")]
    ResponseWebSearchCallCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWebSearchCallWsSearchingTypeLiteral {
    #[serde(rename = "response.web_search_call.searching")]
    ResponseWebSearchCallSearching,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWsCompletedTypeLiteral {
    #[serde(rename = "response.completed")]
    ResponseCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWsCreatedTypeLiteral {
    #[serde(rename = "response.created")]
    ResponseCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWsErrorTypeLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWsFailedTypeLiteral {
    #[serde(rename = "response.failed")]
    ResponseFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWsIncompleteTypeLiteral {
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsesServerEventResponseWsQueuedTypeLiteral {
    #[serde(rename = "response.queued")]
    ResponseQueued,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesSkillReferenceTypeLiteral {
    #[serde(rename = "skill_reference")]
    SkillReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceAllowedModeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceAllowedTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceApplyPatchTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceCustomTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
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
pub enum GenResponsesToolChoiceShellTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceTypesTypeLiteral {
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
pub enum GenResponsesToolCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionFunctionAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionImageGenerationOutputFormatLiteral {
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
pub enum GenResponsesToolDefinitionImageGenerationQualityLiteral {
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
pub enum GenResponsesToolDefinitionImageGenerationSvgReasoningEffortLiteral {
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
pub enum GenResponsesToolDefinitionImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionMcpConnectorIdLiteral {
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
pub enum GenResponsesToolDefinitionMcpRequireApprovalValueArm1Literal {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "never")]
    Never,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolDefinitionProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolImageGenerationOutputFormatLiteral {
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
pub enum GenResponsesToolImageGenerationQualityLiteral {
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
pub enum GenResponsesToolImageGenerationSvgReasoningEffortLiteral {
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
pub enum GenResponsesToolImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolLocalShellTypeLiteral {
    #[serde(rename = "local_shell")]
    LocalShell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolMcpConnectorIdLiteral {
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
pub enum GenResponsesToolMcpRequireApprovalValueArm1Literal {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "never")]
    Never,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolSearchOutputNamespaceToolTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolSearchToolExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolSearchToolTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolTypeLiteral {
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
    #[serde(rename = "web_search_preview_2025_03_11")]
    WebSearchPreview20250311,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolUserLocationTypeLiteral {
    #[serde(rename = "approximate")]
    Approximate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchToolSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchToolSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchToolTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
    #[serde(rename = "web_search_2025_08_26")]
    WebSearch20250826,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchToolUserLocationTypeLiteral {
    #[serde(rename = "approximate")]
    Approximate,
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
pub enum PublicResponsesServiceTierValueLiteral {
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
pub enum PublicResponsesToolChoiceOptionsLiteral {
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
pub enum GenResponsesResponseWebsocketUserMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseWebsocketUserMessageContentUnion {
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
pub enum GenResponsesToolReferenceEntryReferenceUnion {
    Alternative1(Box<GenResponsesFunctionToolReference>),
    Alternative2(Box<GenResponsesCustomToolReference>),
    Alternative3(Box<GenResponsesNamespaceToolReference>),
    Alternative4(Box<GenResponsesMcpToolReference>),
    Alternative5(Box<GenResponsesHostedToolReference>),
}

impl<'de> Deserialize<'de> for GenResponsesToolReferenceEntryReferenceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesFunctionToolReference>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesCustomToolReference>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesNamespaceToolReference>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesMcpToolReference>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesHostedToolReference>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseWebsocketInputItemUnion {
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
    Alternative44(Box<GenResponsesResponseWebsocketUserMessage>),
    Alternative45(
        Box<GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParam>,
    ),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseWebsocketInputItemUnion {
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
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseWebsocketUserMessage>>(&value) {
            return Ok(Self::Alternative44(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParam>,
        >(&value)
        {
            return Ok(Self::Alternative45(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponsesClientEventUnion {
    Alternative1(Box<GenResponsesResponsesClientEventResponseCreate>),
    Alternative2(Box<GenResponsesResponseSteerEvent>),
    Alternative3(Box<GenResponsesResponseContentPartBufferCreateEvent>),
    Alternative4(Box<GenResponsesResponseContentPartBufferAppendEvent>),
    Alternative5(Box<GenResponsesResponseContentPartBufferDeleteEvent>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponsesClientEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesClientEventResponseCreate>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseSteerEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartBufferCreateEvent>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartBufferAppendEvent>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartBufferDeleteEvent>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponsesServerEventUnion {
    Alternative1(Box<GenResponsesResponsesServerEventResponseAudioWsDelta>),
    Alternative2(Box<GenResponsesResponsesServerEventResponseAudioWsDone>),
    Alternative3(Box<GenResponsesResponsesServerEventResponseAudioTranscriptWsDelta>),
    Alternative4(Box<GenResponsesResponsesServerEventResponseAudioTranscriptWsDone>),
    Alternative5(Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDelta>),
    Alternative6(Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDone>),
    Alternative7(Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompleted>),
    Alternative8(Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgress>),
    Alternative9(Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpreting>),
    Alternative10(Box<GenResponsesResponsesServerEventResponseCompactionWsCompacting>),
    Alternative11(Box<GenResponsesResponsesServerEventResponseWsCompleted>),
    Alternative12(Box<GenResponsesResponsesServerEventResponseContentPartWsAdded>),
    Alternative13(Box<GenResponsesResponsesServerEventResponseContentPartWsDone>),
    Alternative14(Box<GenResponsesResponsesServerEventResponseWsCreated>),
    Alternative15(Box<GenResponsesResponsesServerEventResponseFileSearchCallWsCompleted>),
    Alternative16(Box<GenResponsesResponsesServerEventResponseFileSearchCallInWsProgress>),
    Alternative17(Box<GenResponsesResponsesServerEventResponseFileSearchCallWsSearching>),
    Alternative18(Box<GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDelta>),
    Alternative19(Box<GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDone>),
    Alternative20(Box<GenResponsesResponsesServerEventResponseShellCallCommandWsAdded>),
    Alternative21(Box<GenResponsesResponsesServerEventResponseShellCallCommandWsDelta>),
    Alternative22(Box<GenResponsesResponsesServerEventResponseShellCallCommandWsDone>),
    Alternative23(Box<GenResponsesResponsesServerEventResponseShellCallOutputContentWsDelta>),
    Alternative24(Box<GenResponsesResponsesServerEventResponseShellCallOutputContentWsDone>),
    Alternative25(Box<GenResponsesResponsesServerEventResponseInWsProgress>),
    Alternative26(Box<GenResponsesResponsesServerEventResponseWsFailed>),
    Alternative27(Box<GenResponsesResponsesServerEventResponseWsIncomplete>),
    Alternative28(Box<GenResponsesResponsesServerEventResponseOutputItemWsAdded>),
    Alternative29(Box<GenResponsesResponsesServerEventResponseOutputItemWsDone>),
    Alternative30(Box<GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAdded>),
    Alternative31(Box<GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDone>),
    Alternative32(Box<GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDelta>),
    Alternative33(Box<GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDone>),
    Alternative34(Box<GenResponsesResponsesServerEventResponseReasoningTextWsDelta>),
    Alternative35(Box<GenResponsesResponsesServerEventResponseReasoningTextWsDone>),
    Alternative36(Box<GenResponsesResponsesServerEventResponseRefusalWsDelta>),
    Alternative37(Box<GenResponsesResponsesServerEventResponseRefusalWsDone>),
    Alternative38(Box<GenResponsesResponsesServerEventResponseTextWsDelta>),
    Alternative39(Box<GenResponsesResponsesServerEventResponseTextWsDone>),
    Alternative40(Box<GenResponsesResponsesServerEventResponseWebSearchCallWsCompleted>),
    Alternative41(Box<GenResponsesResponsesServerEventResponseWebSearchCallInWsProgress>),
    Alternative42(Box<GenResponsesResponsesServerEventResponseWebSearchCallWsSearching>),
    Alternative43(Box<GenResponsesResponsesServerEventResponseImageGenCallWsCompleted>),
    Alternative44(Box<GenResponsesResponsesServerEventResponseImageGenCallWsGenerating>),
    Alternative45(Box<GenResponsesResponsesServerEventResponseImageGenCallInWsProgress>),
    Alternative46(Box<GenResponsesResponsesServerEventResponseImageGenCallPartialWsImage>),
    Alternative47(Box<GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDelta>),
    Alternative48(Box<GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDone>),
    Alternative49(Box<GenResponsesResponsesServerEventResponseMcpCallWsCompleted>),
    Alternative50(Box<GenResponsesResponsesServerEventResponseMcpCallWsFailed>),
    Alternative51(Box<GenResponsesResponsesServerEventResponseMcpCallInWsProgress>),
    Alternative52(Box<GenResponsesResponsesServerEventResponseMcpListToolsWsCompleted>),
    Alternative53(Box<GenResponsesResponsesServerEventResponseMcpListToolsWsFailed>),
    Alternative54(Box<GenResponsesResponsesServerEventResponseMcpListToolsInWsProgress>),
    Alternative55(Box<GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAdded>),
    Alternative56(Box<GenResponsesResponsesServerEventResponseWsQueued>),
    Alternative57(Box<GenResponsesResponsesServerEventResponseCustomToolCallInputWsDelta>),
    Alternative58(Box<GenResponsesResponsesServerEventResponseCustomToolCallInputWsDone>),
    Alternative59(Box<GenResponsesResponsesServerEventResponseWsError>),
    Alternative60(Box<GenResponsesResponseSteerAcceptedEvent>),
    Alternative61(Box<GenResponsesResponseSteerPendingEvent>),
    Alternative62(Box<GenResponsesResponseSteerFailedEvent>),
    Alternative63(Box<GenResponsesResponseContentPartBufferCreatedEvent>),
    Alternative64(Box<GenResponsesResponseContentPartBufferAppendedEvent>),
    Alternative65(Box<GenResponsesResponseContentPartBufferDeletedEvent>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponsesServerEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseAudioWsDelta>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseAudioWsDone>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseAudioTranscriptWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseAudioTranscriptWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpreting>,
        >(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCompactionWsCompacting>,
        >(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseWsCompleted>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseContentPartWsAdded>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseContentPartWsDone>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseWsCreated>>(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseFileSearchCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseFileSearchCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseFileSearchCallWsSearching>,
        >(&value)
        {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseShellCallCommandWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseShellCallCommandWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseShellCallCommandWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseShellCallOutputContentWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseShellCallOutputContentWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseInWsProgress>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseWsFailed>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseWsIncomplete>>(&value)
        {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseOutputItemWsAdded>>(&value)
        {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseOutputItemWsDone>>(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseReasoningTextWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseReasoningTextWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseRefusalWsDelta>>(&value)
        {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseRefusalWsDone>>(&value)
        {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseTextWsDelta>>(&value)
        {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseTextWsDone>>(&value)
        {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseWebSearchCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseWebSearchCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseWebSearchCallWsSearching>,
        >(&value)
        {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseImageGenCallWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative43(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseImageGenCallWsGenerating>,
        >(&value)
        {
            return Ok(Self::Alternative44(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseImageGenCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative45(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseImageGenCallPartialWsImage>,
        >(&value)
        {
            return Ok(Self::Alternative46(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative47(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative48(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseMcpCallWsCompleted>>(&value)
        {
            return Ok(Self::Alternative49(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseMcpCallWsFailed>>(&value)
        {
            return Ok(Self::Alternative50(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseMcpCallInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative51(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseMcpListToolsWsCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative52(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseMcpListToolsWsFailed>,
        >(&value)
        {
            return Ok(Self::Alternative53(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseMcpListToolsInWsProgress>,
        >(&value)
        {
            return Ok(Self::Alternative54(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAdded>,
        >(&value)
        {
            return Ok(Self::Alternative55(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseWsQueued>>(&value)
        {
            return Ok(Self::Alternative56(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCustomToolCallInputWsDelta>,
        >(&value)
        {
            return Ok(Self::Alternative57(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsesServerEventResponseCustomToolCallInputWsDone>,
        >(&value)
        {
            return Ok(Self::Alternative58(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsesServerEventResponseWsError>>(&value)
        {
            return Ok(Self::Alternative59(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseSteerAcceptedEvent>>(&value) {
            return Ok(Self::Alternative60(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseSteerPendingEvent>>(&value) {
            return Ok(Self::Alternative61(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseSteerFailedEvent>>(&value) {
            return Ok(Self::Alternative62(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartBufferCreatedEvent>>(&value)
        {
            return Ok(Self::Alternative63(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartBufferAppendedEvent>>(&value)
        {
            return Ok(Self::Alternative64(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartBufferDeletedEvent>>(&value)
        {
            return Ok(Self::Alternative65(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesToolDefinitionUnion {
    Alternative1(Box<GenResponsesToolDefinitionFunction>),
    Alternative2(Box<GenResponsesFileSearchTool>),
    Alternative3(Box<GenResponsesComputerTool>),
    Alternative4(Box<GenResponsesComputerUsePreviewTool>),
    Alternative5(Box<GenResponsesWebSearchTool>),
    Alternative6(Box<GenResponsesToolDefinitionMcp>),
    Alternative7(Box<GenResponsesToolDefinitionCodeInterpreter>),
    Alternative8(Box<GenResponsesClockTool>),
    Alternative9(Box<GenResponsesToolDefinitionProgrammaticToolCalling>),
    Alternative10(Box<GenResponsesToolDefinitionImageGeneration>),
    Alternative11(Box<GenResponsesFunctionShellTool>),
    Alternative12(Box<GenResponsesCustomTool>),
    Alternative13(Box<GenResponsesNamespaceTool>),
    Alternative14(Box<GenResponsesToolSearchTool>),
    Alternative15(Box<GenResponsesWebSearchPreviewTool>),
    Alternative16(Box<GenResponsesApplyPatchTool>),
    Alternative17(Box<GenResponsesResponseVideoReadTool>),
}

impl<'de> Deserialize<'de> for PublicResponsesToolDefinitionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolDefinitionFunction>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesFileSearchTool>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerTool>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerUsePreviewTool>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesWebSearchTool>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolDefinitionMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolDefinitionCodeInterpreter>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesClockTool>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesToolDefinitionProgrammaticToolCalling>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolDefinitionImageGeneration>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesFunctionShellTool>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesCustomTool>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesNamespaceTool>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolSearchTool>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesWebSearchPreviewTool>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesApplyPatchTool>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadTool>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesToolReferenceUnion {
    Alternative1(Box<GenResponsesFunctionToolReference>),
    Alternative2(Box<GenResponsesCustomToolReference>),
    Alternative3(Box<GenResponsesNamespaceToolReference>),
    Alternative4(Box<GenResponsesMcpToolReference>),
    Alternative5(Box<GenResponsesHostedToolReference>),
}

impl<'de> Deserialize<'de> for PublicResponsesToolReferenceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesFunctionToolReference>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesCustomToolReference>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesNamespaceToolReference>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesMcpToolReference>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesHostedToolReference>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesToolUnion {
    Alternative1(Box<GenResponsesFunctionTool>),
    Alternative2(Box<GenResponsesFileSearchTool>),
    Alternative3(Box<GenResponsesComputerTool>),
    Alternative4(Box<GenResponsesComputerUsePreviewTool>),
    Alternative5(Box<GenResponsesWebSearchTool>),
    Alternative6(Box<GenResponsesToolMcp>),
    Alternative7(Box<GenResponsesToolCodeInterpreter>),
    Alternative8(Box<GenResponsesClockTool>),
    Alternative9(Box<GenResponsesToolProgrammaticToolCalling>),
    Alternative10(Box<GenResponsesToolImageGeneration>),
    Alternative11(Box<GenResponsesToolLocalShell>),
    Alternative12(Box<GenResponsesFunctionShellTool>),
    Alternative13(Box<GenResponsesCustomTool>),
    Alternative14(Box<GenResponsesNamespaceTool>),
    Alternative15(Box<GenResponsesToolSearchTool>),
    Alternative16(Box<GenResponsesWebSearchPreviewTool>),
    Alternative17(Box<GenResponsesApplyPatchTool>),
    Alternative18(Box<GenResponsesResponseVideoReadTool>),
}

impl<'de> Deserialize<'de> for PublicResponsesToolUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesFunctionTool>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesFileSearchTool>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerTool>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerUsePreviewTool>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesWebSearchTool>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolCodeInterpreter>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesClockTool>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolProgrammaticToolCalling>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolImageGeneration>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolLocalShell>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesFunctionShellTool>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesCustomTool>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesNamespaceTool>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolSearchTool>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesWebSearchPreviewTool>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesApplyPatchTool>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseVideoReadTool>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesToolUpdateEntryUnion {
    Alternative1(Box<GenResponsesToolDefinitionEntry>),
    Alternative2(Box<GenResponsesToolReferenceEntry>),
}

impl<'de> Deserialize<'de> for PublicResponsesToolUpdateEntryUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolDefinitionEntry>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolReferenceEntry>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesToolUpdateUnion {
    Alternative1(Box<GenResponsesReplaceToolUpdate>),
    Alternative2(Box<GenResponsesIncrementalToolUpdate>),
}

impl<'de> Deserialize<'de> for PublicResponsesToolUpdateUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesReplaceToolUpdate>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesIncrementalToolUpdate>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesApplyPatchTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesApplyPatchToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesApplyPatchToolAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesClockTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesClockToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerUsePreviewTool {
    #[serde(rename = "display_height")]
    pub displayHeight: i64,
    #[serde(rename = "display_width")]
    pub displayWidth: i64,
    pub environment: GenResponsesComputerUsePreviewToolEnvironmentLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerUsePreviewToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesCustomTool {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesCustomToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesCustomToolAllowedCallersItemLiteral>>,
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
pub struct GenResponsesCustomToolReference {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesCustomToolReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenResponsesFileSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesFileSearchToolTypeLiteral,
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
    pub rankingOptions: Optional<Box<GenResponsesFileSearchToolRankingOptions>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesFileSearchToolRankingOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "hybrid_search"
    )]
    pub hybridSearch: Optional<Box<GenResponsesFileSearchToolRankingOptionsHybridSearch>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ranker: Optional<GenResponsesFileSearchToolRankingOptionsRankerLiteral>,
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
pub struct GenResponsesFileSearchToolRankingOptionsHybridSearch {
    #[serde(rename = "embedding_weight")]
    pub embeddingWeight: f64,
    #[serde(rename = "text_weight")]
    pub textWeight: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesFunctionShellTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesFunctionShellToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesFunctionShellToolAllowedCallersItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Option<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesFunctionTool {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesFunctionToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesFunctionToolAllowedCallersItemLiteral>>,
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
pub struct GenResponsesFunctionToolReference {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesFunctionToolReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesHostedToolReference {
    #[serde(rename = "type")]
    pub wireType: GenResponsesHostedToolReferenceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesIncrementalToolUpdate {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub add: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub remove: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesMcpToolReference {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesMcpToolReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesNamespaceTool {
    pub description: String,
    pub name: String,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesNamespaceToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesNamespaceToolReference {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesNamespaceToolReferenceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesReplaceToolUpdate {
    pub replace: Vec<Value>,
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
    pub inputTransformations: Optional<Vec<Value>>,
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
    pub serviceTier: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<Value>,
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
pub struct GenResponsesResponseContentPartBufferAppendEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    pub data: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferAppendEventTypeLiteral,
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
pub struct GenResponsesResponseContentPartBufferAppendedEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferAppendedEventTypeLiteral,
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
pub struct GenResponsesResponseContentPartBufferAudio {
    pub format: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferAudioTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseContentPartBufferCreateEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    pub content: Box<GenResponsesResponseContentPartBufferAudio>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferCreateEventTypeLiteral,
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
pub struct GenResponsesResponseContentPartBufferCreatedEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    pub content: Box<GenResponsesResponseContentPartBufferAudio>,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferCreatedEventTypeLiteral,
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
pub struct GenResponsesResponseContentPartBufferDeleteEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferDeleteEventTypeLiteral,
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
pub struct GenResponsesResponseContentPartBufferDeletedEvent {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferDeletedEventTypeLiteral,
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
pub struct GenResponsesResponseConversation {
    pub id: String,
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
pub struct GenResponsesResponseError {
    pub code: GenResponsesResponseErrorCodeLiteral,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub misalignment: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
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
pub struct GenResponsesResponseFunctionShellCallOutputContent {
    pub outcome: Value,
    pub stderr: String,
    pub stdout: String,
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
pub struct GenResponsesResponseFunctionWebSearch {
    pub id: String,
    pub action: Value,
    pub status: GenResponsesResponseFunctionWebSearchStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionWebSearchTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Value>>,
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
pub struct GenResponsesResponseIncompleteDetails {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<GenResponsesResponseIncompleteDetailsReasonLiteral>,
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
pub struct GenResponsesResponseReasoningSummaryPartAddedEventPart {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningSummaryPartAddedEventPartTypeLiteral,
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
pub struct GenResponsesResponseShellCallOutputContentDeltaEventDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stderr: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stdout: Optional<String>,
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
    pub input: Value,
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
    pub code: Value,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseSteerFailedEventErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseSteerFailedEventSteer {
    pub input: Value,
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
pub struct GenResponsesResponseTextConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenResponsesResponseTextConfigVerbosityLiteral>,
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
    pub imageGen: Value,
    #[serde(rename = "web_search")]
    pub webSearch: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Value,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "output_tokens_details")]
    pub outputTokensDetails: Value,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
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
pub struct GenResponsesResponseVideoReadTool {
    pub execution: GenResponsesResponseVideoReadToolExecutionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseVideoReadToolTypeLiteral,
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
pub struct GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParam {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType:
        GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<
        GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamStatusLiteral,
    >,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseWebsocketUserMessage {
    pub content: GenResponsesResponseWebsocketUserMessageContentUnion,
    pub role: GenResponsesResponseWebsocketUserMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseWebsocketUserMessageStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesResponseWebsocketUserMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsesClientEventResponseCreate {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesClientEventResponseCreateTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "access_programs"
    )]
    pub accessPrograms: Optional<Box<GenResponsesResponsesClientEventResponseCreateAccessPrograms>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "background_options"
    )]
    pub backgroundOptions:
        Optional<Box<GenResponsesResponsesClientEventResponseCreateBackgroundOptions>>,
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
    pub image: Optional<Box<GenResponsesResponsesClientEventResponseCreateImage>>,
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
    pub model: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Box<GenResponsesResponsesClientEventResponseCreateModeration>>,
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
    pub prompt: Optional<Box<GenResponsesResponsePrompt>>,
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
        Optional<Box<GenResponsesResponsesClientEventResponseCreatePromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention:
        Optional<GenResponsesResponsesClientEventResponseCreatePromptCacheRetentionLiteral>,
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
    pub serviceTier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "storage_routing"
    )]
    pub storageRouting: Optional<Box<GenResponsesResponsesClientEventResponseCreateStorageRouting>>,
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
    pub streamOptions: Optional<Box<GenResponsesResponsesClientEventResponseCreateStreamOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenResponsesResponseTextConfig>>,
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
    pub truncation: Optional<GenResponsesResponsesClientEventResponseCreateTruncationLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsesClientEventResponseCreateAccessPrograms {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub cyber: Optional<GenResponsesResponsesClientEventResponseCreateAccessProgramsCyberLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsesClientEventResponseCreateBackgroundOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completion_window"
    )]
    pub completionWindow: Optional<
        GenResponsesResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral,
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
pub struct GenResponsesResponsesClientEventResponseCreateImage {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "context_compression"
    )]
    pub contextCompression:
        Optional<GenResponsesResponsesClientEventResponseCreateImageContextCompressionLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsesClientEventResponseCreateModeration {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub policy: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsesClientEventResponseCreatePromptCacheOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "comparison_response_id"
    )]
    pub comparisonResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prewarm: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsesClientEventResponseCreateStorageRouting {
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
pub struct GenResponsesResponsesClientEventResponseCreateStreamOptions {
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
pub struct GenResponsesResponsesServerEventResponseAudioTranscriptWsDelta {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseAudioTranscriptWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseAudioTranscriptWsDone {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseAudioTranscriptWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseAudioWsDelta {
    pub delta: String,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseAudioWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseAudioWsDone {
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseAudioWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDone {
    pub code: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgressTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompletedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpreting {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType:
        GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpretingTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCompactionWsCompacting {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseCompactionWsCompactingTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseContentPartWsAdded {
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
    pub wireType: GenResponsesResponsesServerEventResponseContentPartWsAddedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseContentPartWsDone {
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
    pub wireType: GenResponsesResponsesServerEventResponseContentPartWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCustomToolCallInputWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseCustomToolCallInputWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseCustomToolCallInputWsDone {
    pub input: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseCustomToolCallInputWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseFileSearchCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseFileSearchCallInWsProgressTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseFileSearchCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseFileSearchCallWsCompletedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseFileSearchCallWsSearching {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseFileSearchCallWsSearchingTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDone {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseImageGenCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseImageGenCallInWsProgressTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseImageGenCallPartialWsImage {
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
    pub wireType: GenResponsesResponsesServerEventResponseImageGenCallPartialWsImageTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseImageGenCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseImageGenCallWsCompletedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseImageGenCallWsGenerating {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseImageGenCallWsGeneratingTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseInWsProgress {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseInWsProgressTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDelta {
    pub delta: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDone {
    pub arguments: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpCallInWsProgressTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpCallWsCompletedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpCallWsFailed {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpCallWsFailedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpListToolsInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpListToolsInWsProgressTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpListToolsWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpListToolsWsCompletedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseMcpListToolsWsFailed {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseMcpListToolsWsFailedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseOutputItemWsAdded {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseOutputItemWsAddedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseOutputItemWsDone {
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseOutputItemWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAdded {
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
    pub wireType: GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAddedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAdded {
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
    pub wireType: GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAddedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDone {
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
    pub wireType: GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status:
        Optional<GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneStatusLiteral>,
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
pub struct GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDelta {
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
    pub wireType: GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDone {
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
    pub wireType: GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseReasoningTextWsDelta {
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
    pub wireType: GenResponsesResponsesServerEventResponseReasoningTextWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseReasoningTextWsDone {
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
    pub wireType: GenResponsesResponsesServerEventResponseReasoningTextWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseRefusalWsDelta {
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
    pub wireType: GenResponsesResponsesServerEventResponseRefusalWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseRefusalWsDone {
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
    pub wireType: GenResponsesResponsesServerEventResponseRefusalWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseShellCallCommandWsAdded {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseShellCallCommandWsAddedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseShellCallCommandWsDelta {
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    pub delta: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseShellCallCommandWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseShellCallCommandWsDone {
    pub command: String,
    #[serde(rename = "command_index")]
    pub commandIndex: i64,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseShellCallCommandWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseShellCallOutputContentWsDelta {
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
    pub wireType: GenResponsesResponsesServerEventResponseShellCallOutputContentWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseShellCallOutputContentWsDone {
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
    pub wireType: GenResponsesResponsesServerEventResponseShellCallOutputContentWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseTextWsDelta {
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
    pub wireType: GenResponsesResponsesServerEventResponseTextWsDeltaTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseTextWsDone {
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
    pub wireType: GenResponsesResponsesServerEventResponseTextWsDoneTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWebSearchCallInWsProgress {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWebSearchCallInWsProgressTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWebSearchCallWsCompleted {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWebSearchCallWsCompletedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWebSearchCallWsSearching {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWebSearchCallWsSearchingTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWsCompleted {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWsCompletedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWsCreated {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWsCreatedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWsError {
    pub error: Box<GenResponsesResponsesServerEventResponseWsErrorError>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWsErrorTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWsErrorError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub details: Optional<Box<GenResponsesResponsesServerEventResponseWsErrorErrorDetails>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub headers: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub misalignment:
        Optional<Box<GenResponsesResponsesServerEventResponseWsErrorErrorMisalignment>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsesServerEventResponseWsErrorErrorDetails {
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
pub struct GenResponsesResponsesServerEventResponseWsErrorErrorMisalignment {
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
pub struct GenResponsesResponsesServerEventResponseWsFailed {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWsFailedTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWsIncomplete {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWsIncompleteTypeLiteral,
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
pub struct GenResponsesResponsesServerEventResponseWsQueued {
    pub response: Box<GenResponsesResponse>,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsesServerEventResponseWsQueuedTypeLiteral,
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
pub struct GenResponsesSkillReference {
    #[serde(rename = "skill_id")]
    pub skillId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesSkillReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceAllowed {
    pub mode: GenResponsesToolChoiceAllowedModeLiteral,
    pub tools: Vec<BTreeMap<String, Value>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceAllowedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceApplyPatch {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceApplyPatchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceCustom {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceCustomTypeLiteral,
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceShell {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceTypes {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceTypesTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesToolCodeInterpreterAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolDefinitionCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolDefinitionCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenResponsesToolDefinitionCodeInterpreterAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolDefinitionEntry {
    pub definition: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolDefinitionFunction {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolDefinitionFunctionTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesToolDefinitionFunctionAllowedCallersItemLiteral>>,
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
pub struct GenResponsesToolDefinitionImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolDefinitionImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenResponsesToolDefinitionImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenResponsesToolDefinitionImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<GenResponsesToolDefinitionImageGenerationComplexityLiteral>,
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
    pub inputFidelity: Optional<GenResponsesToolDefinitionImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask: Optional<Box<GenResponsesToolDefinitionImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<GenResponsesToolDefinitionImageGenerationModerationLiteral>,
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
    pub outputFormat: Optional<GenResponsesToolDefinitionImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenResponsesToolDefinitionImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<Box<GenResponsesToolDefinitionImageGenerationSvg>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolDefinitionImageGenerationInputImageMask {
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
pub struct GenResponsesToolDefinitionImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenResponsesToolDefinitionImageGenerationSvgReasoning>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolDefinitionImageGenerationSvgReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenResponsesToolDefinitionImageGenerationSvgReasoningEffortLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolDefinitionMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolDefinitionMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesToolDefinitionMcpAllowedCallersItemLiteral>>,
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
    pub connectorId: Optional<GenResponsesToolDefinitionMcpConnectorIdLiteral>,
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
pub struct GenResponsesToolDefinitionProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolDefinitionProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenResponsesToolImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenResponsesToolImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<GenResponsesToolImageGenerationComplexityLiteral>,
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
    pub inputFidelity: Optional<GenResponsesToolImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask: Optional<Box<GenResponsesToolImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<GenResponsesToolImageGenerationModerationLiteral>,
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
    pub outputFormat: Optional<GenResponsesToolImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenResponsesToolImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<Box<GenResponsesToolImageGenerationSvg>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolImageGenerationInputImageMask {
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
pub struct GenResponsesToolImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenResponsesToolImageGenerationSvgReasoning>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolImageGenerationSvgReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenResponsesToolImageGenerationSvgReasoningEffortLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolLocalShell {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolLocalShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesToolMcpAllowedCallersItemLiteral>>,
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
    pub connectorId: Optional<GenResponsesToolMcpConnectorIdLiteral>,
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
pub struct GenResponsesToolProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolReferenceEntry {
    pub reference: GenResponsesToolReferenceEntryReferenceUnion,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolSearchOutputNamespaceTool {
    pub description: String,
    pub name: String,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolSearchOutputNamespaceToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolSearchToolTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub execution: Optional<GenResponsesToolSearchToolExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesWebSearchPreviewTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesWebSearchPreviewToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes:
        Optional<Vec<GenResponsesWebSearchPreviewToolSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Optional<GenResponsesWebSearchPreviewToolSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenResponsesWebSearchPreviewToolUserLocation>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesWebSearchPreviewToolUserLocation {
    #[serde(rename = "type")]
    pub wireType: GenResponsesWebSearchPreviewToolUserLocationTypeLiteral,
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
pub struct GenResponsesWebSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesWebSearchToolTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_web_access"
    )]
    pub externalWebAccess: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Box<GenResponsesWebSearchToolFilters>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_settings"
    )]
    pub imageSettings: Optional<Box<GenResponsesWebSearchToolImageSettings>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes: Optional<Vec<GenResponsesWebSearchToolSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Optional<GenResponsesWebSearchToolSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenResponsesWebSearchToolUserLocation>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesWebSearchToolFilters {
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
pub struct GenResponsesWebSearchToolImageSettings {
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
pub struct GenResponsesWebSearchToolUserLocation {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub region: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesWebSearchToolUserLocationTypeLiteral>,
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
    pub experimental: Optional<Value>,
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

pub type PublicResponsesResponseWebsocketInputItem = PublicResponsesResponseWebsocketInputItemUnion;
pub type PublicResponsesResponsesClientEvent = PublicResponsesResponsesClientEventUnion;
pub type PublicResponsesResponsesServerEvent = PublicResponsesResponsesServerEventUnion;
pub type PublicResponsesServiceTier = Option<PublicResponsesServiceTierValueLiteral>;
pub type PublicResponsesTool = PublicResponsesToolUnion;
pub type PublicResponsesToolChoiceOptions = PublicResponsesToolChoiceOptionsLiteral;
pub type PublicResponsesToolDefinition = PublicResponsesToolDefinitionUnion;
pub type PublicResponsesToolReference = PublicResponsesToolReferenceUnion;
pub type PublicResponsesToolUpdate = PublicResponsesToolUpdateUnion;
pub type PublicResponsesToolUpdateEntry = PublicResponsesToolUpdateEntryUnion;
impl std::fmt::Debug for GenResponsesApplyPatchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesApplyPatchTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesApplyPatchToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesApplyPatchToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesApplyPatchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesApplyPatchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesClockTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesClockTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesClockToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesClockToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerUsePreviewTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerUsePreviewTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerUsePreviewToolEnvironmentLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerUsePreviewToolEnvironmentLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerUsePreviewToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerUsePreviewToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolTypeLiteral { .. }")
    }
}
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
impl std::fmt::Debug for GenResponsesFileSearchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolRankingOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolRankingOptionsHybridSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolRankingOptionsHybridSearch { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolRankingOptionsRankerLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolRankingOptionsRankerLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionShellTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionShellTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionShellToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionShellToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionShellToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionShellToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionToolAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionToolAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionToolReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesHostedToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesHostedToolReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesHostedToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesHostedToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesIncrementalToolUpdate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesIncrementalToolUpdate { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesNamespaceTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesNamespaceTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesNamespaceToolReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesNamespaceToolReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesNamespaceToolReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesNamespaceToolReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesNamespaceToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesNamespaceToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplaceToolUpdate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplaceToolUpdate { .. }")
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
impl std::fmt::Debug for GenResponsesResponseComputerToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCall { .. }")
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
impl std::fmt::Debug for GenResponsesResponseContentPartBufferAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferAppendedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferAppendedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferAppendedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferAppendedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferAudio { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferAudioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferAudioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferDeleteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferDeleteEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferDeleteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferDeleteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferDeletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferDeletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferDeletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferDeletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConversation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConversation { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCustomToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutput { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFunctionShellCallOutputContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellCallOutputContent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCall { .. }")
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
impl std::fmt::Debug for GenResponsesResponseInstructionsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInstructionsUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDeltaEventDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDeltaEventDelta { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseShellCallOutputContentDoneEventOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseShellCallOutputContentDoneEventOutput { .. }")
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
impl std::fmt::Debug for GenResponsesResponseTextDeltaEventLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDeltaEventLogprob { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextDoneEventLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextDoneEventLogprob { .. }")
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
impl std::fmt::Debug for GenResponsesResponseToolUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolUsage { .. }")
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
impl std::fmt::Debug for GenResponsesResponseVideoReadTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadToolExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadToolExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseVideoReadToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseVideoReadToolTypeLiteral { .. }")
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
impl std::fmt::Debug
    for GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParam
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParam { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebsocketInputItemResponsesCustomToolCallOutputItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebsocketUserMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebsocketUserMessage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebsocketUserMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebsocketUserMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebsocketUserMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebsocketUserMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebsocketUserMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebsocketUserMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseWebsocketUserMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseWebsocketUserMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreate { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateAccessPrograms {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateAccessPrograms { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesClientEventResponseCreateAccessProgramsCyberLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateBackgroundOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateBackgroundOptions { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateBackgroundOptionsCompletionWindowLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateImage { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesClientEventResponseCreateImageContextCompressionLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesClientEventResponseCreateImageContextCompressionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateModeration { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreatePromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreatePromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesClientEventResponseCreatePromptCacheOptionsTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreatePromptCacheRetentionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesClientEventResponseCreatePromptCacheRetentionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateStorageRouting {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateStorageRouting { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateStreamOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateStreamOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateTruncationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateTruncationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesClientEventResponseCreateTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesClientEventResponseCreateTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioTranscriptWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseAudioTranscriptWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioTranscriptWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseAudioTranscriptWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioTranscriptWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseAudioTranscriptWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioTranscriptWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseAudioTranscriptWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseAudioWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseAudioWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseAudioWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseAudioWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseAudioWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDelta { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDone { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCodeInterpreterCallCodeWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgress { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCodeInterpreterCallInWsProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompleted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCodeInterpreterCallWsCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpreting {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpreting { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpretingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCodeInterpreterCallWsInterpretingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCompactionWsCompacting {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCompactionWsCompacting { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCompactionWsCompactingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCompactionWsCompactingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseContentPartWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseContentPartWsAdded { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseContentPartWsAddedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseContentPartWsAddedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseContentPartWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseContentPartWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseContentPartWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseContentPartWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCustomToolCallInputWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCustomToolCallInputWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseCustomToolCallInputWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCustomToolCallInputWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseCustomToolCallInputWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseCustomToolCallInputWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseCustomToolCallInputWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseCustomToolCallInputWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseFileSearchCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseFileSearchCallInWsProgress { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseFileSearchCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseFileSearchCallInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseFileSearchCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseFileSearchCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseFileSearchCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseFileSearchCallWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseFileSearchCallWsSearching {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseFileSearchCallWsSearching { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseFileSearchCallWsSearchingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseFileSearchCallWsSearchingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseFunctionCallArgumentsWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseImageGenCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseImageGenCallInWsProgress { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseImageGenCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseImageGenCallInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseImageGenCallPartialWsImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseImageGenCallPartialWsImage { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseImageGenCallPartialWsImageTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseImageGenCallPartialWsImageTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseImageGenCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseImageGenCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseImageGenCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseImageGenCallWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseImageGenCallWsGenerating {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseImageGenCallWsGenerating { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseImageGenCallWsGeneratingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseImageGenCallWsGeneratingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseInWsProgress { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseInWsProgressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseInWsProgressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseMcpCallArgumentsWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpCallInWsProgress { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallInWsProgressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseMcpCallInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallWsCompletedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseMcpCallWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallWsFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpCallWsFailed { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpCallWsFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpCallWsFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpListToolsInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpListToolsInWsProgress { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseMcpListToolsInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseMcpListToolsInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpListToolsWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpListToolsWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseMcpListToolsWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseMcpListToolsWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpListToolsWsFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseMcpListToolsWsFailed { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseMcpListToolsWsFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseMcpListToolsWsFailedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseOutputItemWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseOutputItemWsAdded { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseOutputItemWsAddedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseOutputItemWsAddedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseOutputItemWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseOutputItemWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseOutputItemWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseOutputItemWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAdded { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAddedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseOutputTextAnnotationWsAddedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAdded { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAddedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseReasoningSummaryPartWsAddedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneStatusLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseReasoningSummaryPartWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseReasoningSummaryTextWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningTextWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseReasoningTextWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningTextWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseReasoningTextWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningTextWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseReasoningTextWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseReasoningTextWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseReasoningTextWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseRefusalWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseRefusalWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseRefusalWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseRefusalWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseRefusalWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseRefusalWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseRefusalWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseRefusalWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseShellCallCommandWsAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseShellCallCommandWsAdded { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseShellCallCommandWsAddedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseShellCallCommandWsAddedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseShellCallCommandWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseShellCallCommandWsDelta { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseShellCallCommandWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseShellCallCommandWsDeltaTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseShellCallCommandWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseShellCallCommandWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseShellCallCommandWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseShellCallCommandWsDoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseShellCallOutputContentWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseShellCallOutputContentWsDelta { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseShellCallOutputContentWsDeltaTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseShellCallOutputContentWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseShellCallOutputContentWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseShellCallOutputContentWsDone { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseShellCallOutputContentWsDoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseShellCallOutputContentWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseTextWsDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseTextWsDelta { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseTextWsDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseTextWsDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseTextWsDone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseTextWsDone { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseTextWsDoneTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseTextWsDoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWebSearchCallInWsProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWebSearchCallInWsProgress { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseWebSearchCallInWsProgressTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseWebSearchCallInWsProgressTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWebSearchCallWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWebSearchCallWsCompleted { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseWebSearchCallWsCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseWebSearchCallWsCompletedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWebSearchCallWsSearching {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWebSearchCallWsSearching { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsesServerEventResponseWebSearchCallWsSearchingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponsesServerEventResponseWebSearchCallWsSearchingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsCompleted { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsCompletedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsCreated { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsCreatedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsCreatedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsErrorError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsErrorError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsErrorErrorDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsErrorErrorDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsErrorErrorMisalignment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsErrorErrorMisalignment { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsFailed { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsIncomplete {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsIncomplete { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsIncompleteTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsIncompleteTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsQueued {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsQueued { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsesServerEventResponseWsQueuedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsesServerEventResponseWsQueuedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesSkillReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesSkillReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesSkillReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesSkillReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceAllowed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowed { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceAllowedModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowedModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceAllowedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceApplyPatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceApplyPatch { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceApplyPatchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceApplyPatchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceCustom { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceCustomTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceCustomTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesToolChoiceShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceShell { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceTypes {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceTypes { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceTypesTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceTypesTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolCodeInterpreterAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolCodeInterpreterAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionCodeInterpreterAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionCodeInterpreterAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionEntry {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionEntry { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionFunction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionFunctionAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionFunctionAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionFunctionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationInputFidelityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationSvgReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationSvgReasoning { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationSvgReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationSvgReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionMcp { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionMcpRequireApprovalValueArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionMcpRequireApprovalValueArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolDefinitionProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolDefinitionProgrammaticToolCallingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationInputFidelityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationSvgReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationSvgReasoning { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationSvgReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationSvgReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolLocalShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolLocalShell { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolLocalShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolLocalShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolMcp { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolMcpRequireApprovalValueArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolMcpRequireApprovalValueArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolProgrammaticToolCallingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolReferenceEntry {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolReferenceEntry { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolReferenceEntryReferenceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolReferenceEntryReferenceUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolSearchOutputNamespaceTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchOutputNamespaceTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolSearchOutputNamespaceToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchOutputNamespaceToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolSearchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolSearchToolExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchToolExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolSearchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolUserLocationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolFilters { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolImageSettings {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolImageSettings { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolUserLocationTypeLiteral { .. }")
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
impl std::fmt::Debug for PublicResponsesResponseWebsocketInputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseWebsocketInputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponsesClientEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponsesClientEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponsesServerEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponsesServerEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesServiceTierValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesServiceTierValueLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesToolChoiceOptionsLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesToolChoiceOptionsLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesToolDefinitionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesToolDefinitionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesToolReferenceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesToolReferenceUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesToolUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesToolUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesToolUpdateEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesToolUpdateEntryUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesToolUpdateUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesToolUpdateUnion { .. }")
    }
}
