// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use crate::{Omittable, RequiredNullable};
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
pub enum GenBetaBetaApplyPatchToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaApplyPatchToolParamTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaApplyPatchToolTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaClockToolParamTypeLiteral {
    #[serde(rename = "clock")]
    Clock,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionClickButtonLiteral {
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "right")]
    Right,
    #[serde(rename = "wheel")]
    Wheel,
    #[serde(rename = "back")]
    Back,
    #[serde(rename = "forward")]
    Forward,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionClickTypeLiteral {
    #[serde(rename = "click")]
    Click,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionDoubleClickTypeLiteral {
    #[serde(rename = "double_click")]
    DoubleClick,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionDragTypeLiteral {
    #[serde(rename = "drag")]
    Drag,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionKeypressTypeLiteral {
    #[serde(rename = "keypress")]
    Keypress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionMoveTypeLiteral {
    #[serde(rename = "move")]
    Move,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionScreenshotTypeLiteral {
    #[serde(rename = "screenshot")]
    Screenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionScrollTypeLiteral {
    #[serde(rename = "scroll")]
    Scroll,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionTypeTypeLiteral {
    #[serde(rename = "type")]
    Type,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerActionWaitTypeLiteral {
    #[serde(rename = "wait")]
    Wait,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaComputerToolParamTypeLiteral {
    #[serde(rename = "computer")]
    Computer,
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
pub enum GenBetaBetaComputerUsePreviewToolParamEnvironmentLiteral {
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
pub enum GenBetaBetaComputerUsePreviewToolParamTypeLiteral {
    #[serde(rename = "computer_use_preview")]
    ComputerUsePreview,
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
pub enum GenBetaBetaCustomToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolParamTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaEasyInputMessageParamPhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaEasyInputMessageParamRoleLiteral {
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
pub enum GenBetaBetaEasyInputMessageParamTypeLiteral {
    #[serde(rename = "message")]
    Message,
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
pub enum GenBetaBetaFileSearchToolParamRankingOptionsRankerLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default-2024-11-15")]
    Default20241115,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFileSearchToolParamTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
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
pub enum GenBetaBetaFunctionShellToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionShellToolParamTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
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
pub enum GenBetaBetaFunctionToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionToolParamTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaNamespaceToolParamTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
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
pub enum GenBetaBetaReplayToolCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolImageGenerationOutputFormatLiteral {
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
pub enum GenBetaBetaReplayToolImageGenerationQualityLiteral {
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
pub enum GenBetaBetaReplayToolImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolLocalShellTypeLiteral {
    #[serde(rename = "local_shell")]
    LocalShell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolMcpConnectorIdLiteral {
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
pub enum GenBetaBetaReplayToolMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaReplayToolProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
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
pub enum GenBetaBetaResponseApplyPatchToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallOperationCreateFileTypeLiteral {
    #[serde(rename = "create_file")]
    CreateFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallOperationDeleteFileTypeLiteral {
    #[serde(rename = "delete_file")]
    DeleteFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallOperationUpdateFileTypeLiteral {
    #[serde(rename = "update_file")]
    UpdateFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallOutputCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseApplyPatchToolCallOutputCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenBetaBetaResponseClockCallOutputParamParamTypeLiteral {
    #[serde(rename = "clock_call_output")]
    ClockCallOutput,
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
pub enum GenBetaBetaResponseClockCallParamParamTypeLiteral {
    #[serde(rename = "clock_call")]
    ClockCall,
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
pub enum GenBetaBetaResponseCodeInterpreterToolCallParamStatusLiteral {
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
pub enum GenBetaBetaResponseCodeInterpreterToolCallParamTypeLiteral {
    #[serde(rename = "code_interpreter_call")]
    CodeInterpreterCall,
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
pub enum GenBetaBetaResponseCompactionItemParamParamTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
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
pub enum GenBetaBetaResponseComputerToolCallOutputScreenshotParamTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallOutputScreenshotTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseComputerToolCallParamTypeLiteral {
    #[serde(rename = "computer_call")]
    ComputerCall,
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
pub enum GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningEffortLiteral {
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
pub enum GenBetaBetaResponseConfigurationUpdateItemParamParamTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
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
pub enum GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral
{
    #[serde(rename = "24h")]
    Value24h,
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
pub enum GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral {
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseConfigurationUpdateItemTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContainerReferenceTypeLiteral {
    #[serde(rename = "container_reference")]
    ContainerReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartAddedEventPartReasoningTextTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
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
pub enum GenBetaBetaResponseContentPartBufferReferenceTypeLiteral {
    #[serde(rename = "content_part_buffer_reference")]
    ContentPartBufferReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartDoneEventPartReasoningTextTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContentPartDoneEventTypeLiteral {
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamAdditionalToolsRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamAgentMessageTypeLiteral {
    #[serde(rename = "agent_message")]
    AgentMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamApplyPatchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamApplyPatchCallTypeLiteral {
    #[serde(rename = "apply_patch_call")]
    ApplyPatchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamCompactionTriggerTypeLiteral {
    #[serde(rename = "compaction_trigger")]
    CompactionTrigger,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamComputerCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamComputerCallOutputTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamCustomToolCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamFunctionCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamImageGenerationCallOutputFormatLiteral {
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
pub enum GenBetaBetaResponseContextInputItemParamImageGenerationCallQualityLiteral {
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
pub enum GenBetaBetaResponseContextInputItemParamImageGenerationCallStatusLiteral {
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
pub enum GenBetaBetaResponseContextInputItemParamImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamItemReferenceTypeLiteral {
    #[serde(rename = "item_reference")]
    ItemReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMcpCallStatusLiteral {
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
pub enum GenBetaBetaResponseContextInputItemParamMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMultiAgentCallActionLiteral {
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
pub enum GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputActionLiteral {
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
pub enum GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutputTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputTypeLiteral {
    #[serde(rename = "multi_agent_call_output")]
    MultiAgentCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamMultiAgentCallTypeLiteral {
    #[serde(rename = "multi_agent_call")]
    MultiAgentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamShellCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamShellCallTypeLiteral {
    #[serde(rename = "shell_call")]
    ShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamToolSearchCallExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamToolSearchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextInputItemParamToolSearchCallTypeLiteral {
    #[serde(rename = "tool_search_call")]
    ToolSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamImageGenerationOutputFormatLiteral {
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
pub enum GenBetaBetaResponseContextToolParamImageGenerationQualityLiteral {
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
pub enum GenBetaBetaResponseContextToolParamImageGenerationSvgReasoningEffortLiteral {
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
pub enum GenBetaBetaResponseContextToolParamImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamLocalShellTypeLiteral {
    #[serde(rename = "local_shell")]
    LocalShell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamMcpConnectorIdLiteral {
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
pub enum GenBetaBetaResponseContextToolParamMcpRequireApprovalArm1Literal {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "never")]
    Never,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseContextToolParamProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCreatedEventTypeLiteral {
    #[serde(rename = "response.created")]
    ResponseCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCurrentTimeReminderParamParamTypeLiteral {
    #[serde(rename = "current_time_reminder")]
    CurrentTimeReminder,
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
pub enum GenBetaBetaResponseCustomToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenBetaBetaResponseCustomToolCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallItemTypeLiteral {
    #[serde(rename = "custom_tool_call")]
    CustomToolCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallOutputCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallOutputCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenBetaBetaResponseCustomToolCallOutputParamTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseCustomToolCallParamTypeLiteral {
    #[serde(rename = "custom_tool_call")]
    CustomToolCall,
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
pub enum GenBetaBetaResponseFileSearchToolCallParamStatusLiteral {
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
pub enum GenBetaBetaResponseFileSearchToolCallParamTypeLiteral {
    #[serde(rename = "file_search_call")]
    FileSearchCall,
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
pub enum GenBetaBetaResponseFormatTextConfigJSONObjectTypeLiteral {
    #[serde(rename = "json_object")]
    JsonObject,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFormatTextConfigTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFormatTextJSONSchemaConfigTypeLiteral {
    #[serde(rename = "json_schema")]
    JsonSchema,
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
pub enum GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral {
    #[serde(rename = "exit")]
    Exit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral {
    #[serde(rename = "timeout")]
    Timeout,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallOutputCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionShellToolCallOutputCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenBetaBetaResponseFunctionToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallItemTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallOutputItemCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallOutputItemCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenBetaBetaResponseFunctionToolCallParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionToolCallParamTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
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
pub enum GenBetaBetaResponseFunctionWebSearchActionFindInPageTypeLiteral {
    #[serde(rename = "find_in_page")]
    FindInPage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionWebSearchActionOpenPageTypeLiteral {
    #[serde(rename = "open_page")]
    OpenPage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionWebSearchActionSearchTypeLiteral {
    #[serde(rename = "search")]
    Search,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseFunctionWebSearchParamStatusLiteral {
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
pub enum GenBetaBetaResponseFunctionWebSearchParamTypeLiteral {
    #[serde(rename = "web_search_call")]
    WebSearchCall,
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
pub enum GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioFileParamTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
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
pub enum GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParamTypeLiteral {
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
pub enum GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParamTypeLiteral {
    #[serde(rename = "audio/pcm")]
    AudioPcm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioURLParamTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioURLTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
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
pub enum GenBetaBetaResponseInputMessageItemRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputMessageItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputMessageItemTypeLiteral {
    #[serde(rename = "message")]
    Message,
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
pub enum GenBetaBetaResponseItemAdditionalToolsRoleLiteral {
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
pub enum GenBetaBetaResponseItemAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemAgentMessageTypeLiteral {
    #[serde(rename = "agent_message")]
    AgentMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral {
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemImageGenerationCallOutputFormatLiteral {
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
pub enum GenBetaBetaResponseItemImageGenerationCallQualityLiteral {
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
pub enum GenBetaBetaResponseItemImageGenerationCallStatusLiteral {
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
pub enum GenBetaBetaResponseItemImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemMcpCallStatusLiteral {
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
pub enum GenBetaBetaResponseItemMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemMultiAgentCallActionLiteral {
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
pub enum GenBetaBetaResponseItemMultiAgentCallOutputActionLiteral {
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
pub enum GenBetaBetaResponseItemMultiAgentCallOutputTypeLiteral {
    #[serde(rename = "multi_agent_call_output")]
    MultiAgentCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemMultiAgentCallTypeLiteral {
    #[serde(rename = "multi_agent_call")]
    MultiAgentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseItemProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseLocalEnvironmentTypeLiteral {
    #[serde(rename = "local")]
    Local,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseMcpCallArgumentsDeltaEventTypeLiteral {
    #[serde(rename = "response.mcp_call_arguments.delta")]
    ResponseMcpCallArgumentsDelta,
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
pub enum GenBetaBetaResponseOutputMessageParamPhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputMessageParamRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputMessageParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseOutputMessageParamTypeLiteral {
    #[serde(rename = "message")]
    Message,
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
pub enum GenBetaBetaResponseReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningDeadlineParamParamReasonLiteral {
    #[serde(rename = "activated")]
    Activated,
    #[serde(rename = "turn_start")]
    TurnStart,
    #[serde(rename = "updated")]
    Updated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningDeadlineParamParamTypeLiteral {
    #[serde(rename = "reasoning_deadline")]
    ReasoningDeadline,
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
pub enum GenBetaBetaResponseReasoningItemParamContentTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningItemParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningItemParamSummaryTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningItemParamTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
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
pub enum GenBetaBetaResponseTextConfigVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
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
pub enum GenBetaBetaResponseToolSearchOutputItemParamParamExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemParamParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseToolSearchOutputItemParamParamTypeLiteral {
    #[serde(rename = "tool_search_output")]
    ToolSearchOutput,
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
pub enum GenBetaBetaToolSearchToolExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolSearchToolParamExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolSearchToolParamTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaToolSearchToolTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolParamSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolParamSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolParamTypeLiteral {
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
    #[serde(rename = "web_search_preview_2025_03_11")]
    WebSearchPreview20250311,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchPreviewToolParamUserLocationTypeLiteral {
    #[serde(rename = "approximate")]
    Approximate,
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
pub enum GenBetaBetaWebSearchToolParamSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchToolParamSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchToolParamTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
    #[serde(rename = "web_search_2025_08_26")]
    WebSearch20250826,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaWebSearchToolParamUserLocationTypeLiteral {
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
pub enum PublicBetaBetaResponseIncludableLiteral {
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
pub enum GenBetaBetaResponseApplyPatchToolCallCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseApplyPatchToolCallCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseApplyPatchToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseApplyPatchToolCallCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseApplyPatchToolCallOperationUnion {
    Alternative1(Box<GenBetaBetaResponseApplyPatchToolCallOperationCreateFile>),
    Alternative2(Box<GenBetaBetaResponseApplyPatchToolCallOperationDeleteFile>),
    Alternative3(Box<GenBetaBetaResponseApplyPatchToolCallOperationUpdateFile>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseApplyPatchToolCallOperationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallOperationCreateFile>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallOperationDeleteFile>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallOperationUpdateFile>>(&value)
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
pub enum GenBetaBetaResponseApplyPatchToolCallOutputCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseApplyPatchToolCallOutputCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseApplyPatchToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseApplyPatchToolCallOutputCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallOutputCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallOutputCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseComputerToolCallActionUnion {
    Alternative1(Box<GenBetaBetaComputerActionClick>),
    Alternative2(Box<GenBetaBetaComputerActionDoubleClick>),
    Alternative3(Box<GenBetaBetaComputerActionDrag>),
    Alternative4(Box<GenBetaBetaComputerActionKeypress>),
    Alternative5(Box<GenBetaBetaComputerActionMove>),
    Alternative6(Box<GenBetaBetaComputerActionScreenshot>),
    Alternative7(Box<GenBetaBetaComputerActionScroll>),
    Alternative8(Box<GenBetaBetaComputerActionType>),
    Alternative9(Box<GenBetaBetaComputerActionWait>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseComputerToolCallActionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionClick>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionDoubleClick>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionDrag>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionKeypress>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionMove>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionScreenshot>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionScroll>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionType>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerActionWait>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseConfigurationUpdateItemParamToolsUnion {
    Alternative1(Box<GenBetaBetaReplaceToolUpdate>),
    Alternative2(Box<GenBetaBetaIncrementalToolUpdate>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseConfigurationUpdateItemParamToolsUnion {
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
pub enum GenBetaBetaResponseConfigurationUpdateItemToolsUnion {
    Alternative1(Box<GenBetaBetaReplaceToolUpdate>),
    Alternative2(Box<GenBetaBetaIncrementalToolUpdate>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseConfigurationUpdateItemToolsUnion {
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
pub enum GenBetaBetaResponseContentPartAddedEventPartUnion {
    Alternative1(Box<GenBetaBetaResponseOutputText>),
    Alternative2(Box<GenBetaBetaResponseOutputRefusal>),
    Alternative3(Box<GenBetaBetaResponseContentPartAddedEventPartReasoningText>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseContentPartAddedEventPartUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputRefusal>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartAddedEventPartReasoningText>>(&value)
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
pub enum GenBetaBetaResponseContentPartBufferAudioFormatUnion {
    Alternative1(Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>),
    Alternative2(Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseContentPartBufferAudioFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>>(&value)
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
pub enum GenBetaBetaResponseContentPartDoneEventPartUnion {
    Alternative1(Box<GenBetaBetaResponseOutputText>),
    Alternative2(Box<GenBetaBetaResponseOutputRefusal>),
    Alternative3(Box<GenBetaBetaResponseContentPartDoneEventPartReasoningText>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseContentPartDoneEventPartUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputRefusal>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContentPartDoneEventPartReasoningText>>(&value)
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
pub enum GenBetaBetaResponseCustomToolCallCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseCustomToolCallCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseCustomToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseCustomToolCallCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseCustomToolCallItemCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseCustomToolCallCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseCustomToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseCustomToolCallItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseCustomToolCallOutputCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseCustomToolCallOutputCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseCustomToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseCustomToolCallOutputCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutputCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutputCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseCustomToolCallOutputItemCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseCustomToolCallOutputCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseCustomToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseCustomToolCallOutputItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutputCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutputCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseCustomToolCallOutputParamOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseCustomToolCallOutputParamOutputUnion {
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
pub enum GenBetaBetaResponseFunctionShellCallOutputContentOutcomeUnion {
    Alternative1(Box<GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeout>),
    Alternative2(Box<GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExit>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionShellCallOutputContentOutcomeUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeout>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExit>,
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
pub enum GenBetaBetaResponseFunctionShellToolCallCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseFunctionShellToolCallCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseFunctionShellToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionShellToolCallCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionShellToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionShellToolCallCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseFunctionShellToolCallEnvironmentValueUnion {
    Alternative1(Box<GenBetaBetaResponseLocalEnvironment>),
    Alternative2(Box<GenBetaBetaResponseContainerReference>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionShellToolCallEnvironmentValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseLocalEnvironment>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseContainerReference>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseFunctionShellToolCallOutputCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseFunctionShellToolCallOutputCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseFunctionShellToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionShellToolCallOutputCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionShellToolCallOutputCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseFunctionShellToolCallOutputCallerProgram>,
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
pub enum GenBetaBetaResponseFunctionToolCallCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseFunctionToolCallCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseFunctionToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionToolCallCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseFunctionToolCallItemCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseFunctionToolCallCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseFunctionToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionToolCallItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseFunctionToolCallOutputItemCallerValueUnion {
    Alternative1(Box<GenBetaBetaResponseFunctionToolCallOutputItemCallerDirect>),
    Alternative2(Box<GenBetaBetaResponseFunctionToolCallOutputItemCallerProgram>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionToolCallOutputItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallOutputItemCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallOutputItemCallerProgram>>(&value)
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
pub enum GenBetaBetaResponseFunctionWebSearchActionUnion {
    Alternative1(Box<GenBetaBetaResponseFunctionWebSearchActionSearch>),
    Alternative2(Box<GenBetaBetaResponseFunctionWebSearchActionOpenPage>),
    Alternative3(Box<GenBetaBetaResponseFunctionWebSearchActionFindInPage>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseFunctionWebSearchActionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionWebSearchActionSearch>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionWebSearchActionOpenPage>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionWebSearchActionFindInPage>>(&value)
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
pub enum GenBetaBetaResponseInputAudioFileFormatUnion {
    Alternative1(Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>),
    Alternative2(Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseInputAudioFileFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>>(&value)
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
pub enum GenBetaBetaResponseInputAudioURLFormatUnion {
    Alternative1(Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>),
    Alternative2(Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>),
}

impl<'de> Deserialize<'de> for GenBetaBetaResponseInputAudioURLFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>>(&value)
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
pub enum PublicBetaBetaReplayToolUnion {
    Alternative1(Box<GenBetaBetaFunctionTool>),
    Alternative2(Box<GenBetaBetaFileSearchTool>),
    Alternative3(Box<GenBetaBetaComputerTool>),
    Alternative4(Box<GenBetaBetaComputerUsePreviewTool>),
    Alternative5(Box<GenBetaBetaWebSearchTool>),
    Alternative6(Box<GenBetaBetaReplayToolMcp>),
    Alternative7(Box<GenBetaBetaReplayToolCodeInterpreter>),
    Alternative8(Box<GenBetaBetaReplayToolProgrammaticToolCalling>),
    Alternative9(Box<GenBetaBetaReplayToolImageGeneration>),
    Alternative10(Box<GenBetaBetaReplayToolLocalShell>),
    Alternative11(Box<GenBetaBetaFunctionShellTool>),
    Alternative12(Box<GenBetaBetaCustomTool>),
    Alternative13(Box<GenBetaBetaNamespaceTool>),
    Alternative14(Box<GenBetaBetaToolSearchTool>),
    Alternative15(Box<GenBetaBetaWebSearchPreviewTool>),
    Alternative16(Box<GenBetaBetaApplyPatchTool>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaReplayToolUnion {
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
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaReplayToolMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaReplayToolCodeInterpreter>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaReplayToolProgrammaticToolCalling>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaReplayToolImageGeneration>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaReplayToolLocalShell>>(&value) {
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
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseContextInputItemParamUnion {
    Alternative1(Box<GenBetaBetaEasyInputMessageParam>),
    Alternative2(Box<GenBetaBetaResponseContextInputItemParamMessage>),
    Alternative3(Box<GenBetaBetaResponseOutputMessageParam>),
    Alternative4(Box<GenBetaBetaResponseFileSearchToolCallParam>),
    Alternative5(Box<GenBetaBetaResponseComputerToolCallParam>),
    Alternative6(Box<GenBetaBetaResponseContextInputItemParamComputerCallOutput>),
    Alternative7(Box<GenBetaBetaResponseFunctionWebSearchParam>),
    Alternative8(Box<GenBetaBetaResponseFunctionToolCallParam>),
    Alternative9(Box<GenBetaBetaResponseContextInputItemParamFunctionCallOutput>),
    Alternative10(Box<GenBetaBetaResponseContextInputItemParamAgentMessage>),
    Alternative11(Box<GenBetaBetaResponseContextInputItemParamMultiAgentCall>),
    Alternative12(Box<GenBetaBetaResponseContextInputItemParamMultiAgentCallOutput>),
    Alternative13(Box<GenBetaBetaResponseContextInputItemParamToolSearchCall>),
    Alternative14(Box<GenBetaBetaResponseToolSearchOutputItemParamParam>),
    Alternative15(Box<GenBetaBetaResponseContextInputItemParamAdditionalTools>),
    Alternative16(Box<GenBetaBetaResponseConfigurationUpdateItemParamParam>),
    Alternative17(Box<GenBetaBetaResponseReasoningItemParam>),
    Alternative18(Box<GenBetaBetaResponseReasoningDeadlineParamParam>),
    Alternative19(Box<GenBetaBetaResponseCurrentTimeReminderParamParam>),
    Alternative20(Box<GenBetaBetaResponseClockCallParamParam>),
    Alternative21(Box<GenBetaBetaResponseClockCallOutputParamParam>),
    Alternative22(Box<GenBetaBetaResponseCompactionItemParamParam>),
    Alternative23(Box<GenBetaBetaResponseContextInputItemParamImageGenerationCall>),
    Alternative24(Box<GenBetaBetaResponseCodeInterpreterToolCallParam>),
    Alternative25(Box<GenBetaBetaResponseContextInputItemParamLocalShellCall>),
    Alternative26(Box<GenBetaBetaResponseContextInputItemParamLocalShellCallOutput>),
    Alternative27(Box<GenBetaBetaResponseContextInputItemParamShellCall>),
    Alternative28(Box<GenBetaBetaResponseContextInputItemParamShellCallOutput>),
    Alternative29(Box<GenBetaBetaResponseContextInputItemParamApplyPatchCall>),
    Alternative30(Box<GenBetaBetaResponseContextInputItemParamApplyPatchCallOutput>),
    Alternative31(Box<GenBetaBetaResponseContextInputItemParamMcpListTools>),
    Alternative32(Box<GenBetaBetaResponseContextInputItemParamMcpApprovalRequest>),
    Alternative33(Box<GenBetaBetaResponseContextInputItemParamMcpApprovalResponse>),
    Alternative34(Box<GenBetaBetaResponseContextInputItemParamMcpCall>),
    Alternative35(Box<GenBetaBetaResponseCustomToolCallOutputParam>),
    Alternative36(Box<GenBetaBetaResponseCustomToolCallParam>),
    Alternative37(Box<GenBetaBetaResponseContextInputItemParamCompactionTrigger>),
    Alternative38(Box<GenBetaBetaResponseContextInputItemParamItemReference>),
    Alternative39(Box<GenBetaBetaResponseContextInputItemParamProgram>),
    Alternative40(Box<GenBetaBetaResponseContextInputItemParamProgramOutput>),
    Alternative41(Box<GenBetaBetaResponseContextInputItemParamCustomToolCallOutput>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseContextInputItemParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaEasyInputMessageParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamMessage>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputMessageParam>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFileSearchToolCallParam>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseComputerToolCallParam>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamComputerCallOutput>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionWebSearchParam>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallParam>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamFunctionCallOutput>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamAgentMessage>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamMultiAgentCall>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseContextInputItemParamMultiAgentCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamToolSearchCall>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseToolSearchOutputItemParamParam>>(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamAdditionalTools>>(&value)
        {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseConfigurationUpdateItemParamParam>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningItemParam>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseReasoningDeadlineParamParam>>(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCurrentTimeReminderParamParam>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCallParamParam>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCallOutputParamParam>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCompactionItemParamParam>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseContextInputItemParamImageGenerationCall>,
        >(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterToolCallParam>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamLocalShellCall>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseContextInputItemParamLocalShellCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamShellCall>>(&value)
        {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamApplyPatchCall>>(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseContextInputItemParamApplyPatchCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamMcpListTools>>(&value)
        {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamMcpApprovalRequest>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseContextInputItemParamMcpApprovalResponse>,
        >(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamMcpCall>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutputParam>>(&value)
        {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallParam>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamCompactionTrigger>>(&value)
        {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamItemReference>>(&value)
        {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamProgram>>(&value)
        {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextInputItemParamProgramOutput>>(&value)
        {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseContextInputItemParamCustomToolCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative41(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseContextToolParamUnion {
    Alternative1(Box<GenBetaBetaFunctionToolParam>),
    Alternative2(Box<GenBetaBetaFileSearchToolParam>),
    Alternative3(Box<GenBetaBetaComputerToolParam>),
    Alternative4(Box<GenBetaBetaComputerUsePreviewToolParam>),
    Alternative5(Box<GenBetaBetaWebSearchToolParam>),
    Alternative6(Box<GenBetaBetaResponseContextToolParamMcp>),
    Alternative7(Box<GenBetaBetaResponseContextToolParamCodeInterpreter>),
    Alternative8(Box<GenBetaBetaClockToolParam>),
    Alternative9(Box<GenBetaBetaResponseContextToolParamProgrammaticToolCalling>),
    Alternative10(Box<GenBetaBetaResponseContextToolParamImageGeneration>),
    Alternative11(Box<GenBetaBetaResponseContextToolParamLocalShell>),
    Alternative12(Box<GenBetaBetaFunctionShellToolParam>),
    Alternative13(Box<GenBetaBetaCustomToolParam>),
    Alternative14(Box<GenBetaBetaNamespaceToolParam>),
    Alternative15(Box<GenBetaBetaToolSearchToolParam>),
    Alternative16(Box<GenBetaBetaWebSearchPreviewToolParam>),
    Alternative17(Box<GenBetaBetaApplyPatchToolParam>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseContextToolParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFunctionToolParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFileSearchToolParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerToolParam>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaComputerUsePreviewToolParam>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaWebSearchToolParam>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseContextToolParamMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextToolParamCodeInterpreter>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaClockToolParam>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextToolParamProgrammaticToolCalling>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseContextToolParamImageGeneration>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseContextToolParamLocalShell>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaFunctionShellToolParam>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaCustomToolParam>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaNamespaceToolParam>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaToolSearchToolParam>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaWebSearchPreviewToolParam>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaApplyPatchToolParam>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseFormatTextConfigUnion {
    Alternative1(Box<GenBetaBetaResponseFormatTextConfigText>),
    Alternative2(Box<GenBetaBetaResponseFormatTextJSONSchemaConfig>),
    Alternative3(Box<GenBetaBetaResponseFormatTextConfigJSONObject>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseFormatTextConfigUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFormatTextConfigText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFormatTextJSONSchemaConfig>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFormatTextConfigJSONObject>>(&value)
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
pub enum PublicBetaBetaResponseFunctionCallOutputItemUnion {
    Alternative1(Box<GenBetaBetaResponseInputTextContent>),
    Alternative2(Box<GenBetaBetaResponseInputImageContent>),
    Alternative3(Box<GenBetaBetaResponseInputFileContent>),
    Alternative4(Box<GenBetaBetaResponseToolAudio>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseFunctionCallOutputItemUnion {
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
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseToolAudio>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseInputAudioContentParamUnion {
    Alternative1(Box<GenBetaBetaResponseInputAudioURLParam>),
    Alternative2(Box<GenBetaBetaResponseInputAudioFileParam>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseInputAudioContentParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputAudioURLParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputAudioFileParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseInputAudioFormatUnion {
    Alternative1(Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>),
    Alternative2(Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseInputAudioFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam>>(&value)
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
pub enum PublicBetaBetaResponseInputContentUnion {
    Alternative1(Box<GenBetaBetaResponseInputText>),
    Alternative2(Box<GenBetaBetaResponseInputImage>),
    Alternative3(Box<GenBetaBetaResponseInputFile>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseInputContentUnion {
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
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseInputItemUnion {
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
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseInputItemUnion {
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
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaResponseItemUnion {
    Alternative1(Box<GenBetaBetaResponseInputMessageItem>),
    Alternative2(Box<GenBetaBetaResponseOutputMessage>),
    Alternative3(Box<GenBetaBetaResponseFileSearchToolCall>),
    Alternative4(Box<GenBetaBetaResponseComputerToolCall>),
    Alternative5(Box<GenBetaBetaResponseComputerToolCallOutputItem>),
    Alternative6(Box<GenBetaBetaResponseFunctionWebSearch>),
    Alternative7(Box<GenBetaBetaResponseFunctionToolCallItem>),
    Alternative8(Box<GenBetaBetaResponseFunctionToolCallOutputItem>),
    Alternative9(Box<GenBetaBetaResponseItemAgentMessage>),
    Alternative10(Box<GenBetaBetaResponseItemMultiAgentCall>),
    Alternative11(Box<GenBetaBetaResponseItemMultiAgentCallOutput>),
    Alternative12(Box<GenBetaBetaResponseToolSearchCall>),
    Alternative13(Box<GenBetaBetaResponseToolSearchOutputItem>),
    Alternative14(Box<GenBetaBetaResponseItemAdditionalTools>),
    Alternative15(Box<GenBetaBetaResponseConfigurationUpdateItem>),
    Alternative16(Box<GenBetaBetaResponseReasoningItem>),
    Alternative17(Box<GenBetaBetaResponseReasoningDeadline>),
    Alternative18(Box<GenBetaBetaResponseCurrentTimeReminder>),
    Alternative19(Box<GenBetaBetaResponseClockCall>),
    Alternative20(Box<GenBetaBetaResponseClockCallOutput>),
    Alternative21(Box<GenBetaBetaResponseItemProgram>),
    Alternative22(Box<GenBetaBetaResponseItemProgramOutput>),
    Alternative23(Box<GenBetaBetaResponseCompactionItem>),
    Alternative24(Box<GenBetaBetaResponseItemImageGenerationCall>),
    Alternative25(Box<GenBetaBetaResponseCodeInterpreterToolCall>),
    Alternative26(Box<GenBetaBetaResponseItemLocalShellCall>),
    Alternative27(Box<GenBetaBetaResponseItemLocalShellCallOutput>),
    Alternative28(Box<GenBetaBetaResponseFunctionShellToolCall>),
    Alternative29(Box<GenBetaBetaResponseFunctionShellToolCallOutput>),
    Alternative30(Box<GenBetaBetaResponseApplyPatchToolCall>),
    Alternative31(Box<GenBetaBetaResponseApplyPatchToolCallOutput>),
    Alternative32(Box<GenBetaBetaResponseItemMcpListTools>),
    Alternative33(Box<GenBetaBetaResponseItemMcpApprovalRequest>),
    Alternative34(Box<GenBetaBetaResponseItemMcpApprovalResponse>),
    Alternative35(Box<GenBetaBetaResponseItemMcpCall>),
    Alternative36(Box<GenBetaBetaResponseCustomToolCallItem>),
    Alternative37(Box<GenBetaBetaResponseCustomToolCallOutputItem>),
    Alternative38(Box<GenBetaBetaResponseVideoMetadataCall>),
    Alternative39(Box<GenBetaBetaResponseVideoReadCall>),
    Alternative40(Box<GenBetaBetaResponseVideoMetadataCallOutput>),
    Alternative41(Box<GenBetaBetaResponseVideoReadCallOutput>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaResponseItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseInputMessageItem>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseOutputMessage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseComputerToolCall>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseComputerToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionWebSearch>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallItem>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemAgentMessage>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemMultiAgentCall>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemMultiAgentCallOutput>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseToolSearchCall>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseToolSearchOutputItem>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemAdditionalTools>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseConfigurationUpdateItem>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningItem>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseReasoningDeadline>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCurrentTimeReminder>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCall>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseClockCallOutput>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemProgram>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemProgramOutput>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCompactionItem>>(&value) {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemImageGenerationCall>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemLocalShellCall>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemLocalShellCallOutput>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseFunctionShellToolCall>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaResponseFunctionShellToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCall>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseApplyPatchToolCallOutput>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemMcpListTools>>(&value) {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemMcpApprovalRequest>>(&value) {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemMcpApprovalResponse>>(&value) {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseItemMcpCall>>(&value) {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallItem>>(&value) {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseCustomToolCallOutputItem>>(&value) {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoMetadataCall>>(&value) {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadCall>>(&value) {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoMetadataCallOutput>>(&value) {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaResponseVideoReadCallOutput>>(&value) {
            return Ok(Self::Alternative41(v));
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaApplyPatchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaApplyPatchToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaApplyPatchToolParamAllowedCallersItemLiteral>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaClockToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaClockToolParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionClick {
    pub button: GenBetaBetaComputerActionClickButtonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionClickTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionDoubleClick {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionDoubleClickTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionDrag {
    pub path: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionDragTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionKeypress {
    pub keys: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionKeypressTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionMove {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionMoveTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionScreenshot {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionScreenshotTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionScroll {
    #[serde(rename = "scroll_x")]
    pub scrollX: i64,
    #[serde(rename = "scroll_y")]
    pub scrollY: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionScrollTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionType {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionTypeTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaComputerActionWait {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerActionWaitTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaComputerToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerToolParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaComputerUsePreviewToolParam {
    #[serde(rename = "display_height")]
    pub displayHeight: i64,
    #[serde(rename = "display_width")]
    pub displayWidth: i64,
    pub environment: GenBetaBetaComputerUsePreviewToolParamEnvironmentLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaComputerUsePreviewToolParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaCustomToolParam {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "async"
    )]
    pub wireAsync: Omittable<bool>,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaCustomToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaCustomToolParamAllowedCallersItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Omittable<bool>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub description: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub format: Omittable<Value>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaEasyInputMessageParam {
    pub content: Value,
    pub role: GenBetaBetaEasyInputMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenBetaBetaEasyInputMessageParamPhaseLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenBetaBetaEasyInputMessageParamTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFileSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFileSearchToolTypeLiteral,
    #[serde(rename = "vector_store_ids")]
    pub vectorStoreIds: Vec<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Value>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaFileSearchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFileSearchToolParamTypeLiteral,
    #[serde(rename = "vector_store_ids")]
    pub vectorStoreIds: Vec<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "max_num_results"
    )]
    pub maxNumResults: Omittable<i64>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "ranking_options"
    )]
    pub rankingOptions: Omittable<Box<GenBetaBetaFileSearchToolParamRankingOptions>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaFileSearchToolParamRankingOptions {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "hybrid_search"
    )]
    pub hybridSearch: Omittable<Box<GenBetaBetaFileSearchToolParamRankingOptionsHybridSearch>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ranker: Omittable<GenBetaBetaFileSearchToolParamRankingOptionsRankerLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "score_threshold"
    )]
    pub scoreThreshold: Omittable<f64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaFileSearchToolParamRankingOptionsHybridSearch {
    #[serde(rename = "embedding_weight")]
    pub embeddingWeight: f64,
    #[serde(rename = "text_weight")]
    pub textWeight: f64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFileSearchToolRankingOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "hybrid_search"
    )]
    pub hybridSearch: Optional<Value>,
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
    pub environment: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaFunctionShellToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFunctionShellToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaFunctionShellToolParamAllowedCallersItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Value>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaFunctionToolParam {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "async"
    )]
    pub wireAsync: Omittable<bool>,
    pub name: String,
    pub parameters: RequiredNullable<BTreeMap<String, Value>>,
    pub strict: RequiredNullable<bool>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFunctionToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaFunctionToolParamAllowedCallersItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Omittable<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_schema"
    )]
    pub outputSchema: Optional<BTreeMap<String, Value>>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaNamespaceToolParam {
    pub description: String,
    pub name: String,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaNamespaceToolParamTypeLiteral,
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
pub struct GenBetaBetaReplayToolCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaReplayToolCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenBetaBetaReplayToolCodeInterpreterAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaReplayToolImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaReplayToolImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenBetaBetaReplayToolImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenBetaBetaReplayToolImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<GenBetaBetaReplayToolImageGenerationComplexityLiteral>,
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
    pub inputFidelity: Optional<GenBetaBetaReplayToolImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask: Optional<Box<GenBetaBetaReplayToolImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<GenBetaBetaReplayToolImageGenerationModerationLiteral>,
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
    pub outputFormat: Optional<GenBetaBetaReplayToolImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenBetaBetaReplayToolImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<Box<GenBetaBetaReplayToolImageGenerationSvg>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaReplayToolImageGenerationInputImageMask {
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
pub struct GenBetaBetaReplayToolImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaReplayToolLocalShell {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaReplayToolLocalShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaReplayToolMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaReplayToolMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenBetaBetaReplayToolMcpAllowedCallersItemLiteral>>,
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
    pub connectorId: Optional<GenBetaBetaReplayToolMcpConnectorIdLiteral>,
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
pub struct GenBetaBetaReplayToolProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaReplayToolProgrammaticToolCallingTypeLiteral,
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
    pub operation: GenBetaBetaResponseApplyPatchToolCallOperationUnion,
    pub status: GenBetaBetaResponseApplyPatchToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseApplyPatchToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenBetaBetaResponseApplyPatchToolCallCallerValueUnion>>,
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
pub struct GenBetaBetaResponseApplyPatchToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallCallerProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallOperationCreateFile {
    pub diff: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallOperationCreateFileTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallOperationDeleteFile {
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallOperationDeleteFileTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallOperationUpdateFile {
    pub diff: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallOperationUpdateFileTypeLiteral,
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
    pub caller: Optional<Option<GenBetaBetaResponseApplyPatchToolCallOutputCallerValueUnion>>,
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
pub struct GenBetaBetaResponseApplyPatchToolCallOutputCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallOutputCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseApplyPatchToolCallOutputCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseApplyPatchToolCallOutputCallerProgramTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseClockCallOutputParamParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseClockCallOutputParamParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseClockCallParamParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseClockCallParamParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCodeInterpreterToolCallParam {
    pub id: String,
    pub code: RequiredNullable<String>,
    #[serde(rename = "container_id")]
    pub containerId: String,
    pub outputs: RequiredNullable<Vec<Value>>,
    pub status: GenBetaBetaResponseCodeInterpreterToolCallParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCodeInterpreterToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCodeInterpreterToolCallParamAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCodeInterpreterToolCallParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCompactionItemParamParam {
    #[serde(rename = "encrypted_content")]
    pub encryptedContent: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCompactionItemParamParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCompactionItemParamParamAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCompactionItemParamParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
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
    pub action: Optional<GenBetaBetaResponseComputerToolCallActionUnion>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseComputerToolCallOutputScreenshotParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseComputerToolCallOutputScreenshotParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseComputerToolCallParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "pending_safety_checks")]
    pub pendingSafetyChecks: Vec<Box<GenBetaBetaResponseComputerToolCallParamPendingSafetyCheck>>,
    pub status: GenBetaBetaResponseComputerToolCallParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseComputerToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub action: Omittable<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub actions: Omittable<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseComputerToolCallParamAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseComputerToolCallParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseComputerToolCallParamPendingSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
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
    pub tools: Optional<GenBetaBetaResponseConfigurationUpdateItemToolsUnion>,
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
    pub tools: Optional<GenBetaBetaResponseConfigurationUpdateItemParamToolsUnion>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseConfigurationUpdateItemParamParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseConfigurationUpdateItemParamParamAgent>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub reasoning: Omittable<Box<GenBetaBetaResponseConfigurationUpdateItemParamParamReasoning>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub text: Omittable<Box<GenBetaBetaResponseConfigurationUpdateItemParamParamText>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub tools: Omittable<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamParamReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort:
        Optional<GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub experimental:
        Omittable<Box<GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningExperimental>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningExperimental {
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub persistent: Omittable<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamParamText {
    pub format: Value,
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
    pub persistent: Optional<
        Box<GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistent>,
    >,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistent {
    pub deadline: GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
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
    pub persistent: Box<GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistent>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistent {
    pub deadline:
        GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral,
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
pub struct GenBetaBetaResponseContainerReference {
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContainerReferenceTypeLiteral,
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
    pub part: GenBetaBetaResponseContentPartAddedEventPartUnion,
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
pub struct GenBetaBetaResponseContentPartAddedEventPartReasoningText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartAddedEventPartReasoningTextTypeLiteral,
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
    pub format: GenBetaBetaResponseContentPartBufferAudioFormatUnion,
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
pub struct GenBetaBetaResponseContentPartBufferReference {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartBufferReferenceTypeLiteral,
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
    pub part: GenBetaBetaResponseContentPartDoneEventPartUnion,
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
pub struct GenBetaBetaResponseContentPartDoneEventPartReasoningText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContentPartDoneEventPartReasoningTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamAdditionalTools {
    pub role: GenBetaBetaResponseContextInputItemParamAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamAdditionalToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamAdditionalToolsAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamAdditionalToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamAgentMessage {
    pub author: String,
    pub content: Vec<Value>,
    pub recipient: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamAgentMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamAgentMessageAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamAgentMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamApplyPatchCall {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub operation: Value,
    pub status: GenBetaBetaResponseContextInputItemParamApplyPatchCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamApplyPatchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamApplyPatchCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamApplyPatchCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamApplyPatchCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamCompactionTrigger {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamCompactionTriggerTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamCompactionTriggerAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamCompactionTriggerAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamComputerCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Box<GenBetaBetaResponseComputerToolCallOutputScreenshotParam>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamComputerCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledged_safety_checks"
    )]
    pub acknowledgedSafetyChecks: Optional<
        Vec<Box<GenBetaBetaResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck>>,
    >,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamComputerCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseContextInputItemParamComputerCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamComputerCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamCustomToolCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamCustomToolCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamCustomToolCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseContextInputItemParamCustomToolCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamCustomToolCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamFunctionCallOutput {
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamFunctionCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamFunctionCallOutputAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseContextInputItemParamFunctionCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamFunctionCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamImageGenerationCall {
    pub id: String,
    pub result: RequiredNullable<String>,
    pub status: GenBetaBetaResponseContextInputItemParamImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenBetaBetaResponseContextInputItemParamImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamImageGenerationCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background:
        Optional<GenBetaBetaResponseContextInputItemParamImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub error: Omittable<Box<GenBetaBetaResponseContextInputItemParamImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat:
        Optional<GenBetaBetaResponseContextInputItemParamImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality:
        Optional<GenBetaBetaResponseContextInputItemParamImageGenerationCallQualityLiteral>,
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
        skip_serializing_if = "Omittable::IsMissing",
        rename = "svg_usage"
    )]
    pub svgUsage:
        Omittable<Box<GenBetaBetaResponseContextInputItemParamImageGenerationCallSvgUsage>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamImageGenerationCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamImageGenerationCallError {
    pub code: RequiredNullable<String>,
    pub message: String,
    pub param: RequiredNullable<String>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "moderation_details"
    )]
    pub moderationDetails: Omittable<
        Box<GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetails>,
    >,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage: GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamImageGenerationCallSvgUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    pub model: String,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamItemReference {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamItemReferenceAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenBetaBetaResponseContextInputItemParamItemReferenceTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamItemReferenceAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamLocalShellCall {
    pub id: String,
    pub action: Box<GenBetaBetaResponseContextInputItemParamLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseContextInputItemParamLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamLocalShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamLocalShellCallAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamLocalShellCallActionTypeLiteral,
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
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamLocalShellCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamLocalShellCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseContextInputItemParamLocalShellCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamLocalShellCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamMcpApprovalRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamMcpApprovalRequestAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpApprovalRequestAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpApprovalResponse {
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamMcpApprovalResponseAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpApprovalResponseAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamMcpCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamMcpCallAgent>>,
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
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenBetaBetaResponseContextInputItemParamMcpCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenBetaBetaResponseContextInputItemParamMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamMcpListToolsAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpListToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMcpListToolsTool {
    #[serde(rename = "input_schema")]
    pub inputSchema: Value,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotations: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMessage {
    pub content: Vec<Value>,
    pub role: GenBetaBetaResponseContextInputItemParamMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamMessageAgent>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenBetaBetaResponseContextInputItemParamMessageStatusLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenBetaBetaResponseContextInputItemParamMessageTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMultiAgentCall {
    pub action: GenBetaBetaResponseContextInputItemParamMultiAgentCallActionLiteral,
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamMultiAgentCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamMultiAgentCallAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMultiAgentCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMultiAgentCallOutput {
    pub action: GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputActionLiteral,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutput>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutput {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub annotations: Omittable<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamProgramTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamProgramAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamProgramAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenBetaBetaResponseContextInputItemParamProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamProgramOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamProgramOutputAgent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamProgramOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamShellCall {
    pub action: Box<GenBetaBetaResponseContextInputItemParamShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamShellCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseContextInputItemParamShellCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamShellCallAction {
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
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamShellCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamShellCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenBetaBetaResponseFunctionShellCallOutputContentParam>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamShellCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseContextInputItemParamShellCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamShellCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamToolSearchCall {
    pub arguments: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextInputItemParamToolSearchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseContextInputItemParamToolSearchCallAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub execution:
        Omittable<GenBetaBetaResponseContextInputItemParamToolSearchCallExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseContextInputItemParamToolSearchCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextInputItemParamToolSearchCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextToolParamCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenBetaBetaResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextToolParamImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub action: Omittable<GenBetaBetaResponseContextToolParamImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub background: Omittable<GenBetaBetaResponseContextToolParamImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub complexity: Omittable<GenBetaBetaResponseContextToolParamImageGenerationComplexityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "frame_count"
    )]
    pub frameCount: Omittable<i64>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "frame_duration_ms"
    )]
    pub frameDurationMs: Omittable<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_fidelity"
    )]
    pub inputFidelity:
        Optional<GenBetaBetaResponseContextToolParamImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask:
        Omittable<Box<GenBetaBetaResponseContextToolParamImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub model: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub moderation: Omittable<GenBetaBetaResponseContextToolParamImageGenerationModerationLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "output_compression"
    )]
    pub outputCompression: Omittable<i64>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat:
        Omittable<GenBetaBetaResponseContextToolParamImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Omittable<i64>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub quality: Omittable<GenBetaBetaResponseContextToolParamImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub size: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub svg: Omittable<Box<GenBetaBetaResponseContextToolParamImageGenerationSvg>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamImageGenerationInputImageMask {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub model: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaBetaResponseContextToolParamImageGenerationSvgReasoning>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamImageGenerationSvgReasoning {
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub effort:
        Omittable<GenBetaBetaResponseContextToolParamImageGenerationSvgReasoningEffortLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamLocalShell {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextToolParamLocalShellTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextToolParamMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenBetaBetaResponseContextToolParamMcpAllowedCallersItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools: Optional<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub authorization: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "connector_id"
    )]
    pub connectorId: Omittable<GenBetaBetaResponseContextToolParamMcpConnectorIdLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Omittable<bool>,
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
        skip_serializing_if = "Omittable::IsMissing",
        rename = "server_description"
    )]
    pub serverDescription: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "server_url"
    )]
    pub serverUrl: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "tunnel_id"
    )]
    pub tunnelId: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseContextToolParamProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseContextToolParamProgrammaticToolCallingTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConversation {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConversationParam {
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCurrentTimeReminderParamParam {
    pub id: String,
    #[serde(rename = "current_time")]
    pub currentTime: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCurrentTimeReminderParamParamTypeLiteral,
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
    pub caller: Optional<Option<GenBetaBetaResponseCustomToolCallCallerValueUnion>>,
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
pub struct GenBetaBetaResponseCustomToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallCallerProgramTypeLiteral,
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
pub struct GenBetaBetaResponseCustomToolCallItem {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub input: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallItemTypeLiteral,
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenBetaBetaResponseCustomToolCallItemCallerValueUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    pub status: GenBetaBetaResponseCustomToolCallItemStatusLiteral,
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
    pub caller: Optional<Option<GenBetaBetaResponseCustomToolCallOutputCallerValueUnion>>,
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
pub struct GenBetaBetaResponseCustomToolCallOutputCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallOutputCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseCustomToolCallOutputCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallOutputCallerProgramTypeLiteral,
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
    pub caller: Optional<Option<GenBetaBetaResponseCustomToolCallOutputItemCallerValueUnion>>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCustomToolCallOutputParam {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: GenBetaBetaResponseCustomToolCallOutputParamOutputUnion,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallOutputParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallOutputParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCustomToolCallOutputParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCustomToolCallParam {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "async"
    )]
    pub wireAsync: Omittable<bool>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub input: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseCustomToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseCustomToolCallParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub namespace: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseCustomToolCallParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFileSearchToolCallParam {
    pub id: String,
    pub queries: Vec<String>,
    pub status: GenBetaBetaResponseFileSearchToolCallParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFileSearchToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFileSearchToolCallParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Box<GenBetaBetaResponseFileSearchToolCallParamResult>>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFileSearchToolCallParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFileSearchToolCallParamResult {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<BTreeMap<String, Value>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub filename: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub score: Omittable<f64>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub text: Omittable<String>,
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
pub struct GenBetaBetaResponseFormatTextConfigJSONObject {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFormatTextConfigJSONObjectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFormatTextConfigText {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFormatTextConfigTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFormatTextJSONSchemaConfig {
    pub name: String,
    pub schema: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFormatTextJSONSchemaConfigTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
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
    pub outcome: GenBetaBetaResponseFunctionShellCallOutputContentOutcomeUnion,
    pub stderr: String,
    pub stdout: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExit {
    #[serde(rename = "exit_code")]
    pub exitCode: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeout {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFunctionShellCallOutputContentParam {
    pub outcome: Value,
    pub stderr: String,
    pub stdout: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCall {
    pub id: String,
    pub action: Box<GenBetaBetaResponseFunctionShellToolCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment:
        Optional<Option<GenBetaBetaResponseFunctionShellToolCallEnvironmentValueUnion>>,
    pub status: GenBetaBetaResponseFunctionShellToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionShellToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenBetaBetaResponseFunctionShellToolCallCallerValueUnion>>,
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
pub struct GenBetaBetaResponseFunctionShellToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellToolCallCallerProgramTypeLiteral,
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
    pub caller: Optional<Option<GenBetaBetaResponseFunctionShellToolCallOutputCallerValueUnion>>,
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
pub struct GenBetaBetaResponseFunctionShellToolCallOutputCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellToolCallOutputCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionShellToolCallOutputCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionShellToolCallOutputCallerProgramTypeLiteral,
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
    pub caller: Optional<Option<GenBetaBetaResponseFunctionToolCallCallerValueUnion>>,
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
pub struct GenBetaBetaResponseFunctionToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallCallerProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionToolCallItem {
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallItemTypeLiteral,
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionToolCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenBetaBetaResponseFunctionToolCallItemCallerValueUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    pub status: GenBetaBetaResponseFunctionToolCallItemStatusLiteral,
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
    pub caller: Optional<Option<GenBetaBetaResponseFunctionToolCallOutputItemCallerValueUnion>>,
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
pub struct GenBetaBetaResponseFunctionToolCallOutputItemCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallOutputItemCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionToolCallOutputItemCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallOutputItemCallerProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFunctionToolCallParam {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "async"
    )]
    pub wireAsync: Omittable<bool>,
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionToolCallParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub namespace: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenBetaBetaResponseFunctionToolCallParamStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFunctionToolCallParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionWebSearch {
    pub id: String,
    pub action: GenBetaBetaResponseFunctionWebSearchActionUnion,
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
pub struct GenBetaBetaResponseFunctionWebSearchActionFindInPage {
    pub pattern: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionWebSearchActionFindInPageTypeLiteral,
    pub url: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionWebSearchActionOpenPage {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionWebSearchActionOpenPageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseFunctionWebSearchActionSearch {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionWebSearchActionSearchTypeLiteral,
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
pub struct GenBetaBetaResponseFunctionWebSearchAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFunctionWebSearchParam {
    pub id: String,
    pub action: Value,
    pub status: GenBetaBetaResponseFunctionWebSearchParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseFunctionWebSearchParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseFunctionWebSearchParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseFunctionWebSearchParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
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
    pub format: Optional<GenBetaBetaResponseInputAudioFileFormatUnion>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseInputAudioFileParam {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputAudioFileParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub format: Omittable<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpoint>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ttl: Omittable<GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointTtlLiteral>,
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
pub struct GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam {
    #[serde(rename = "sample_rate")]
    pub sampleRate: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParamTypeLiteral,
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
    pub format: Optional<GenBetaBetaResponseInputAudioURLFormatUnion>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseInputAudioURLParam {
    #[serde(rename = "audio_url")]
    pub audioUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputAudioURLParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub format: Omittable<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpoint>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpoint {
    pub mode: GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ttl: Omittable<GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointTtlLiteral>,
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
pub struct GenBetaBetaResponseInputMessageItem {
    pub id: String,
    pub content: Vec<Value>,
    pub role: GenBetaBetaResponseInputMessageItemRoleLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputMessageItemTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseInputMessageItemAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseInputMessageItemStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputMessageItemAgent {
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
pub struct GenBetaBetaResponseItemAdditionalTools {
    pub id: String,
    pub role: GenBetaBetaResponseItemAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemAdditionalToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemAdditionalToolsAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemAdditionalToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemAgentMessage {
    pub id: String,
    pub author: String,
    pub content: Vec<Value>,
    pub recipient: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemAgentMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemAgentMessageAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemAgentMessageAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemImageGenerationCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub result: Optional<String>,
    pub status: GenBetaBetaResponseItemImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenBetaBetaResponseItemImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemImageGenerationCallAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenBetaBetaResponseItemImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaBetaResponseItemImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenBetaBetaResponseItemImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenBetaBetaResponseItemImageGenerationCallQualityLiteral>,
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
    pub svgUsage: Optional<Box<GenBetaBetaResponseItemImageGenerationCallSvgUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemImageGenerationCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemImageGenerationCallError {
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
        Optional<Box<GenBetaBetaResponseItemImageGenerationCallErrorModerationDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage:
        GenBetaBetaResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemImageGenerationCallSvgUsage {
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
pub struct GenBetaBetaResponseItemLocalShellCall {
    pub id: String,
    pub action: Box<GenBetaBetaResponseItemLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenBetaBetaResponseItemLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemLocalShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemLocalShellCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemLocalShellCallActionTypeLiteral,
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
pub struct GenBetaBetaResponseItemLocalShellCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemLocalShellCallOutputAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseItemLocalShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemLocalShellCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemMcpApprovalRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemMcpApprovalRequestAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpApprovalRequestAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpApprovalResponse {
    pub id: String,
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemMcpApprovalResponseAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpApprovalResponseAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemMcpCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemMcpCallAgent>>,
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
    pub status: Optional<GenBetaBetaResponseItemMcpCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenBetaBetaResponseItemMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemMcpListToolsAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpListToolsAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMcpListToolsTool {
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
pub struct GenBetaBetaResponseItemMultiAgentCall {
    pub id: String,
    pub action: GenBetaBetaResponseItemMultiAgentCallActionLiteral,
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemMultiAgentCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemMultiAgentCallAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMultiAgentCallAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMultiAgentCallOutput {
    pub id: String,
    pub action: GenBetaBetaResponseItemMultiAgentCallOutputActionLiteral,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenBetaBetaResponseOutputText>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemMultiAgentCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemMultiAgentCallOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemMultiAgentCallOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemProgramTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemProgramAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemProgramAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenBetaBetaResponseItemProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseItemProgramOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseItemProgramOutputAgent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseItemProgramOutputAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseLocalEnvironment {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseLocalEnvironmentTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseOutputMessageParam {
    pub id: String,
    pub content: Vec<Value>,
    pub role: GenBetaBetaResponseOutputMessageParamRoleLiteral,
    pub status: GenBetaBetaResponseOutputMessageParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseOutputMessageParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseOutputMessageParamAgent>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenBetaBetaResponseOutputMessageParamPhaseLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseOutputMessageParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseReasoningDeadlineParamParam {
    pub id: String,
    pub deadline: String,
    pub reason: GenBetaBetaResponseReasoningDeadlineParamParamReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningDeadlineParamParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseReasoningItemParam {
    pub id: String,
    pub summary: Vec<Box<GenBetaBetaResponseReasoningItemParamSummary>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseReasoningItemParamAgent>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub content: Omittable<Vec<Box<GenBetaBetaResponseReasoningItemParamContent>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "encrypted_content"
    )]
    pub encryptedContent: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenBetaBetaResponseReasoningItemParamStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseReasoningItemParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseReasoningItemParamContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningItemParamContentTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseReasoningItemParamSummary {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseReasoningItemParamSummaryTypeLiteral,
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
pub struct GenBetaBetaResponseTextConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenBetaBetaResponseTextConfigVerbosityLiteral>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseToolSearchOutputItemParamParam {
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseToolSearchOutputItemParamParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaBetaResponseToolSearchOutputItemParamParamAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub execution: Omittable<GenBetaBetaResponseToolSearchOutputItemParamParamExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaBetaResponseToolSearchOutputItemParamParamStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaResponseToolSearchOutputItemParamParamAgent {
    #[serde(rename = "agent_name")]
    pub agentName: String,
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
    pub output: Value,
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
    pub output: Value,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaToolSearchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaToolSearchToolParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub execution: Omittable<GenBetaBetaToolSearchToolParamExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<Value>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaWebSearchPreviewToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaWebSearchPreviewToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes:
        Omittable<Vec<GenBetaBetaWebSearchPreviewToolParamSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Omittable<GenBetaBetaWebSearchPreviewToolParamSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenBetaBetaWebSearchPreviewToolParamUserLocation>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaWebSearchPreviewToolParamUserLocation {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaWebSearchPreviewToolParamUserLocationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub region: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub timezone: Optional<String>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaWebSearchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaWebSearchToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "external_web_access"
    )]
    pub externalWebAccess: Omittable<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Box<GenBetaBetaWebSearchToolParamFilters>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "image_settings"
    )]
    pub imageSettings: Omittable<Box<GenBetaBetaWebSearchToolParamImageSettings>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes:
        Omittable<Vec<GenBetaBetaWebSearchToolParamSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Omittable<GenBetaBetaWebSearchToolParamSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenBetaBetaWebSearchToolParamUserLocation>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaWebSearchToolParamFilters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_domains"
    )]
    pub allowedDomains: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaWebSearchToolParamImageSettings {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caption: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_results"
    )]
    pub maxResults: Optional<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaBetaWebSearchToolParamUserLocation {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub region: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenBetaBetaWebSearchToolParamUserLocationTypeLiteral>,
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

pub type PublicBetaBetaReplayTool = PublicBetaBetaReplayToolUnion;
pub type PublicBetaBetaResponseContextInputItemParam =
    PublicBetaBetaResponseContextInputItemParamUnion;
pub type PublicBetaBetaResponseContextToolParam = PublicBetaBetaResponseContextToolParamUnion;
pub type PublicBetaBetaResponseFormatTextConfig = PublicBetaBetaResponseFormatTextConfigUnion;
pub type PublicBetaBetaResponseFunctionCallOutputItem =
    PublicBetaBetaResponseFunctionCallOutputItemUnion;
pub type PublicBetaBetaResponseFunctionCallOutputItemList = Vec<Value>;
pub type PublicBetaBetaResponseIncludable = PublicBetaBetaResponseIncludableLiteral;
pub type PublicBetaBetaResponseInput = Vec<Value>;
pub type PublicBetaBetaResponseInputAudioContentParam =
    PublicBetaBetaResponseInputAudioContentParamUnion;
pub type PublicBetaBetaResponseInputAudioFormat = PublicBetaBetaResponseInputAudioFormatUnion;
pub type PublicBetaBetaResponseInputContent = PublicBetaBetaResponseInputContentUnion;
pub type PublicBetaBetaResponseInputItem = PublicBetaBetaResponseInputItemUnion;
pub type PublicBetaBetaResponseInputMessageContentList = Vec<Value>;
pub type PublicBetaBetaResponseItem = PublicBetaBetaResponseItemUnion;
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
impl std::fmt::Debug for GenBetaBetaApplyPatchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaApplyPatchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaApplyPatchToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaApplyPatchToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaApplyPatchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaApplyPatchToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaApplyPatchToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaApplyPatchToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaClockToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaClockToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaClockToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaClockToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionClick {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionClick { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionClickButtonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionClickButtonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionClickTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionClickTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionDoubleClick {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionDoubleClick { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionDoubleClickTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionDoubleClickTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionDrag {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionDrag { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionDragTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionDragTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionKeypress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionKeypress { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionKeypressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionKeypressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionMove {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionMove { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionMoveTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionMoveTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionScreenshot {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionScreenshot { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionScreenshotTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionScreenshotTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionScroll {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionScroll { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionScrollTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionScrollTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionType {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionType { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionTypeTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionTypeTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionWait {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionWait { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerActionWaitTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerActionWaitTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaComputerUsePreviewToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerUsePreviewToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerUsePreviewToolParamEnvironmentLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerUsePreviewToolParamEnvironmentLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaComputerUsePreviewToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaComputerUsePreviewToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaCustomToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaEasyInputMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaEasyInputMessageParamPhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessageParamPhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaEasyInputMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaEasyInputMessageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessageParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaFileSearchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolParamRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolParamRankingOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolParamRankingOptionsHybridSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolParamRankingOptionsHybridSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolParamRankingOptionsRankerLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolParamRankingOptionsRankerLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolRankingOptions { .. }")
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
impl std::fmt::Debug for GenBetaBetaFunctionShellToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionShellToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionShellToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionShellToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionShellToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionShellToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaFunctionToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaIncrementalToolUpdate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaIncrementalToolUpdate { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaNamespaceTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaNamespaceToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaNamespaceToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaReplayToolCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolCodeInterpreterAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolCodeInterpreterAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationInputFidelityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolLocalShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolLocalShell { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolLocalShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolLocalShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolMcp { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaReplayToolProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaReplayToolProgrammaticToolCallingTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOperationCreateFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOperationCreateFile { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOperationCreateFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOperationCreateFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOperationDeleteFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOperationDeleteFile { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOperationDeleteFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOperationDeleteFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOperationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOperationUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOperationUpdateFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOperationUpdateFile { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOperationUpdateFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOperationUpdateFileTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseApplyPatchToolCallOutputCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseApplyPatchToolCallOutputCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseClockCallOutputParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallOutputParamParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallOutputParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallOutputParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseClockCallParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallParamParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseClockCallParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseClockCallParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCallParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCallParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCodeInterpreterToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCodeInterpreterToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemParamParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemParamParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemParamParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCompactionItemParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCompactionItemParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallActionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallActionUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputScreenshotParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputScreenshotParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputScreenshotParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputScreenshotParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallOutputScreenshotTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallOutputScreenshotTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallParamPendingSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallParamPendingSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseComputerToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseComputerToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamParamReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamParamReasoning { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningEffortLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningEffortLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseConfigurationUpdateItemParamParamReasoningExperimental { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamParamText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamParamText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug
    for GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistent
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistent { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral { .. }")} }
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemParamToolsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemParamToolsUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistent { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemToolsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemToolsUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConfigurationUpdateItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConfigurationUpdateItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContainerReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContainerReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContainerReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContainerReferenceTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseContentPartAddedEventPartReasoningText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartAddedEventPartReasoningText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartAddedEventPartReasoningTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartAddedEventPartReasoningTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartAddedEventPartUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartAddedEventPartUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferAudioFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferAudioFormatUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartBufferReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartBufferReferenceTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseContentPartDoneEventPartReasoningText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartDoneEventPartReasoningText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartDoneEventPartReasoningTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartDoneEventPartReasoningTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartDoneEventPartUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartDoneEventPartUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContentPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContentPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamAdditionalToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamAdditionalToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamAgentMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamAgentMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamAgentMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamAgentMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamAgentMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamAgentMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamApplyPatchCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamApplyPatchCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamApplyPatchCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamApplyPatchCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamApplyPatchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamApplyPatchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamApplyPatchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamCompactionTrigger {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamCompactionTrigger { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamCompactionTriggerAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamCompactionTriggerAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamCompactionTriggerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamCompactionTriggerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamComputerCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamComputerCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamComputerCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamComputerCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamComputerCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamComputerCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamComputerCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamComputerCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamCustomToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamCustomToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamCustomToolCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamCustomToolCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamCustomToolCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamCustomToolCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamCustomToolCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamFunctionCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamFunctionCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamFunctionCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamFunctionCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamFunctionCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamImageGenerationCallActionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamImageGenerationCallAgent { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseContextInputItemParamImageGenerationCallBackgroundLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamImageGenerationCallBackgroundLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetails
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaBetaResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaBetaResponseContextInputItemParamImageGenerationCallOutputFormatLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamImageGenerationCallOutputFormatLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamImageGenerationCallQualityLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamImageGenerationCallStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamImageGenerationCallTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamItemReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamItemReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamItemReferenceAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamItemReferenceAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamItemReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamItemReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamLocalShellCallActionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamLocalShellCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamLocalShellCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamLocalShellCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamLocalShellCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpApprovalRequestAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpApprovalRequestAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamMcpApprovalRequestTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpApprovalResponseAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpApprovalResponseAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamMcpApprovalResponseTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpListToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpListToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMultiAgentCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMultiAgentCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMultiAgentCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMultiAgentCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputActionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutputTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamMultiAgentCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamMultiAgentCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamMultiAgentCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamProgramAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamProgramAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamProgramOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamProgramOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamToolSearchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamToolSearchCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamToolSearchCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamToolSearchCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamToolSearchCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextInputItemParamToolSearchCallExecutionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamToolSearchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamToolSearchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextInputItemParamToolSearchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextInputItemParamToolSearchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextToolParamImageGenerationInputFidelityLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextToolParamImageGenerationOutputFormatLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationSvgReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationSvgReasoning { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseContextToolParamImageGenerationSvgReasoningEffortLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextToolParamImageGenerationSvgReasoningEffortLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamLocalShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamLocalShell { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamLocalShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamLocalShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamMcp { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamMcpRequireApprovalArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamMcpRequireApprovalArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseContextToolParamProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseContextToolParamProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseContextToolParamProgrammaticToolCallingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConversation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConversation { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseConversationParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseConversationParam { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseCurrentTimeReminderParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCurrentTimeReminderParamParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCurrentTimeReminderParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCurrentTimeReminderParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallItemCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallItemTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputItemCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputParamOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputParamOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseCustomToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseCustomToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallParamResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallParamResult { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFileSearchToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFileSearchToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFormatTextConfigJSONObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFormatTextConfigJSONObject { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFormatTextConfigJSONObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFormatTextConfigJSONObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFormatTextConfigText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFormatTextConfigText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFormatTextConfigTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFormatTextConfigTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFormatTextJSONSchemaConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFormatTextJSONSchemaConfig { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFormatTextJSONSchemaConfigTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFormatTextJSONSchemaConfigTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExit { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeout {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeout { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellCallOutputContentOutcomeUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellCallOutputContentOutcomeUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellCallOutputContentParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellCallOutputContentParam { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallEnvironmentValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallEnvironmentValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutputCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseFunctionShellToolCallOutputCallerDirectTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutputCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseFunctionShellToolCallOutputCallerProgramTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionShellToolCallOutputCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionShellToolCallOutputCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallItemCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallItemTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseFunctionToolCallOutputItemCallerProgramTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallOutputItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallOutputItemCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchActionFindInPage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchActionFindInPage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchActionFindInPageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchActionFindInPageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchActionOpenPage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchActionOpenPage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchActionOpenPageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchActionOpenPageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchActionSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchActionSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchActionSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchActionSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchActionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchActionUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseFunctionWebSearchParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseFunctionWebSearchParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFileFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFileFormatUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFileParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFileParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputAudioFileParamPromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFileParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFileParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputAudioFormatBetaEncodedAudioFormatParamTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputAudioFormatBetaRawAudioFormatParamTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioURL {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioURL { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioURLFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioURLFormatUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioURLParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioURLParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioURLParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioURLParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioURLTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioURLTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputAudioUrlParamPromptCacheBreakpointTtlLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseInputMessageItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputMessageItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputMessageItemAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputMessageItemAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputMessageItemRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputMessageItemRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputMessageItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputMessageItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseInputMessageItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseInputMessageItemTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseItemAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemAdditionalToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemAdditionalToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemAgentMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemAgentMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemAgentMessageAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemAgentMessageAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemAgentMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemAgentMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallErrorModerationDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallErrorModerationDetails { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaBetaResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemImageGenerationCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpApprovalRequestAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpApprovalRequestAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpApprovalResponseAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpApprovalResponseAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpListToolsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpListToolsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCallAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCallAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCallOutputActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCallOutputActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCallOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCallOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemMultiAgentCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemMultiAgentCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemProgram { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemProgramAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemProgramAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemProgramOutputAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemProgramOutputAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseItemProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseItemProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseLocalEnvironment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseLocalEnvironment { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseLocalEnvironmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseLocalEnvironmentTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageParamPhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageParamPhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseOutputMessageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseOutputMessageParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineParamParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineParamParamReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineParamParamReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningDeadlineParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningDeadlineParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParamContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParamContent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParamContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParamContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParamSummary {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParamSummary { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParamSummaryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParamSummaryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseReasoningItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseReasoningItemParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseServiceTierValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseServiceTierValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseStatusLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamParamAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamParamAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamParamExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamParamExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaResponseToolSearchOutputItemParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaResponseToolSearchOutputItemParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaToolSearchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolSearchToolParamExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchToolParamExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaToolSearchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaToolSearchToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolParamSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolParamSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolParamSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolParamSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolParamUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolParamUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchPreviewToolParamUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchPreviewToolParamUserLocationTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaWebSearchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolParamFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParamFilters { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolParamImageSettings {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParamImageSettings { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolParamSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParamSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolParamSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParamSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolParamUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParamUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaWebSearchToolParamUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaWebSearchToolParamUserLocationTypeLiteral { .. }")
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
impl std::fmt::Debug for PublicBetaBetaReplayToolUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaReplayToolUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseContextInputItemParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseContextInputItemParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseContextToolParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseContextToolParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseFormatTextConfigUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseFormatTextConfigUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseFunctionCallOutputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseFunctionCallOutputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseIncludableLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseIncludableLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseInputAudioContentParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseInputAudioContentParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseInputAudioFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseInputAudioFormatUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseInputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseInputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaResponseItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaResponseItemUnion { .. }")
    }
}
