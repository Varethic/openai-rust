// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use crate::{Omittable, RequiredNullable};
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
pub enum GenResponsesApplyPatchToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesApplyPatchToolParamTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesApplyPatchToolTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesClockToolParamTypeLiteral {
    #[serde(rename = "clock")]
    Clock,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesClockToolTypeLiteral {
    #[serde(rename = "clock")]
    Clock,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCompactedResponseImageContextCompressionLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCompactedResponseObjectLiteral {
    #[serde(rename = "response.compaction")]
    ResponseCompaction,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionClickButtonLiteral {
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
pub enum GenResponsesComputerActionClickTypeLiteral {
    #[serde(rename = "click")]
    Click,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionDoubleClickTypeLiteral {
    #[serde(rename = "double_click")]
    DoubleClick,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionDragTypeLiteral {
    #[serde(rename = "drag")]
    Drag,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionKeypressTypeLiteral {
    #[serde(rename = "keypress")]
    Keypress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionMoveTypeLiteral {
    #[serde(rename = "move")]
    Move,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionScreenshotTypeLiteral {
    #[serde(rename = "screenshot")]
    Screenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionScrollTypeLiteral {
    #[serde(rename = "scroll")]
    Scroll,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionTypeTypeLiteral {
    #[serde(rename = "type")]
    Type,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerActionWaitTypeLiteral {
    #[serde(rename = "wait")]
    Wait,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerToolParamTypeLiteral {
    #[serde(rename = "computer")]
    Computer,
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
pub enum GenResponsesComputerUsePreviewToolParamEnvironmentLiteral {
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
pub enum GenResponsesComputerUsePreviewToolParamTypeLiteral {
    #[serde(rename = "computer_use_preview")]
    ComputerUsePreview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesComputerUsePreviewToolTypeLiteral {
    #[serde(rename = "computer_use_preview")]
    ComputerUsePreview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesContainerAutoMemoryLimitLiteral {
    #[serde(rename = "1g")]
    Value1g,
    #[serde(rename = "4g")]
    Value4g,
    #[serde(rename = "16g")]
    Value16g,
    #[serde(rename = "64g")]
    Value64g,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesContainerAutoTypeLiteral {
    #[serde(rename = "container_auto")]
    ContainerAuto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesContainerNetworkPolicyAllowlistTypeLiteral {
    #[serde(rename = "allowlist")]
    Allowlist,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesContainerNetworkPolicyDisabledTypeLiteral {
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesContainerReferenceTypeLiteral {
    #[serde(rename = "container_reference")]
    ContainerReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCustomToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCustomToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCustomToolParamTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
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
pub enum GenResponsesEasyInputMessageParamPhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesEasyInputMessageParamRoleLiteral {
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
pub enum GenResponsesEasyInputMessageParamTypeLiteral {
    #[serde(rename = "message")]
    Message,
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
pub enum GenResponsesFileSearchToolParamRankingOptionsRankerLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default-2024-11-15")]
    Default20241115,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFileSearchToolParamTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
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
pub enum GenResponsesFunctionShellToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFunctionShellToolParamTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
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
pub enum GenResponsesFunctionToolParamAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesFunctionToolParamTypeLiteral {
    #[serde(rename = "function")]
    Function,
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
pub enum GenResponsesInlineSkillSourceMediaTypeLiteral {
    #[serde(rename = "application/zip")]
    ApplicationZip,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInlineSkillSourceTypeLiteral {
    #[serde(rename = "base64")]
    Base64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInlineSkillTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInputTokenCountResponseObjectLiteral {
    #[serde(rename = "response.input_tokens")]
    ResponseInputTokens,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesLocalEnvironmentTypeLiteral {
    #[serde(rename = "local")]
    Local,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesMcpToolCallErrorHTTPErrorTypeLiteral {
    #[serde(rename = "http_error")]
    HttpError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesMcpToolCallErrorMcpProtocolErrorTypeLiteral {
    #[serde(rename = "mcp_protocol_error")]
    McpProtocolError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesMcpToolCallErrorMcpToolExecutionErrorTypeLiteral {
    #[serde(rename = "mcp_tool_execution_error")]
    McpToolExecutionError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesMcpToolReferenceTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesNamespaceToolParamTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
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
pub enum GenResponsesReplayToolCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolImageGenerationOutputFormatLiteral {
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
pub enum GenResponsesReplayToolImageGenerationQualityLiteral {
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
pub enum GenResponsesReplayToolImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolLocalShellTypeLiteral {
    #[serde(rename = "local_shell")]
    LocalShell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolMcpConnectorIdLiteral {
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
pub enum GenResponsesReplayToolMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesReplayToolProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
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
pub enum GenResponsesResponseApplyPatchToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallOperationCreateFileTypeLiteral {
    #[serde(rename = "create_file")]
    CreateFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallOperationDeleteFileTypeLiteral {
    #[serde(rename = "delete_file")]
    DeleteFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallOperationUpdateFileTypeLiteral {
    #[serde(rename = "update_file")]
    UpdateFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallOutputCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseApplyPatchToolCallOutputCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenResponsesResponseClockCallOutputParamParamTypeLiteral {
    #[serde(rename = "clock_call_output")]
    ClockCallOutput,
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
pub enum GenResponsesResponseClockCallParamParamTypeLiteral {
    #[serde(rename = "clock_call")]
    ClockCall,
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
pub enum GenResponsesResponseCodeInterpreterToolCallParamStatusLiteral {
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
pub enum GenResponsesResponseCodeInterpreterToolCallParamTypeLiteral {
    #[serde(rename = "code_interpreter_call")]
    CodeInterpreterCall,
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
pub enum GenResponsesResponseCompactionItemParamParamTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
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
pub enum GenResponsesResponseComputerToolCallActionClickButtonLiteral {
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
pub enum GenResponsesResponseComputerToolCallActionClickTypeLiteral {
    #[serde(rename = "click")]
    Click,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionDoubleClickTypeLiteral {
    #[serde(rename = "double_click")]
    DoubleClick,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionDragTypeLiteral {
    #[serde(rename = "drag")]
    Drag,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionKeypressTypeLiteral {
    #[serde(rename = "keypress")]
    Keypress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionMoveTypeLiteral {
    #[serde(rename = "move")]
    Move,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionScreenshotTypeLiteral {
    #[serde(rename = "screenshot")]
    Screenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionScrollTypeLiteral {
    #[serde(rename = "scroll")]
    Scroll,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionTypeTypeLiteral {
    #[serde(rename = "type")]
    Type,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallActionWaitTypeLiteral {
    #[serde(rename = "wait")]
    Wait,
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
pub enum GenResponsesResponseComputerToolCallOutputScreenshotParamTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallOutputScreenshotTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseComputerToolCallParamTypeLiteral {
    #[serde(rename = "computer_call")]
    ComputerCall,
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
pub enum GenResponsesResponseConfigurationUpdateItemParamParamTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseConfigurationUpdateItemParamReasoningEffortValueLiteral {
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
pub enum GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral
{
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseConfigurationUpdateItemParamTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseConfigurationUpdateItemReasoningEffortValueLiteral {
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
pub enum GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral {
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseConfigurationUpdateItemTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContainerReferenceTypeLiteral {
    #[serde(rename = "container_reference")]
    ContainerReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartAddedEventPartReasoningTextTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartAddedEventTypeLiteral {
    #[serde(rename = "response.content_part.added")]
    ResponseContentPartAdded,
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
pub enum GenResponsesResponseContentPartBufferReferenceTypeLiteral {
    #[serde(rename = "content_part_buffer_reference")]
    ContentPartBufferReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartDoneEventPartReasoningTextTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContentPartDoneEventTypeLiteral {
    #[serde(rename = "response.content_part.done")]
    ResponseContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamAdditionalToolsRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamApplyPatchCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamApplyPatchCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamApplyPatchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamApplyPatchCallTypeLiteral {
    #[serde(rename = "apply_patch_call")]
    ApplyPatchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamCompactionTriggerTypeLiteral {
    #[serde(rename = "compaction_trigger")]
    CompactionTrigger,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamComputerCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamComputerCallOutputTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamCustomToolCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamFunctionCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamImageGenerationCallOutputFormatLiteral {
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
pub enum GenResponsesResponseContextInputItemParamImageGenerationCallQualityLiteral {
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
pub enum GenResponsesResponseContextInputItemParamImageGenerationCallStatusLiteral {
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
pub enum GenResponsesResponseContextInputItemParamImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamItemReferenceTypeLiteral {
    #[serde(rename = "item_reference")]
    ItemReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamMcpCallStatusLiteral {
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
pub enum GenResponsesResponseContextInputItemParamMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamShellCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamShellCallTypeLiteral {
    #[serde(rename = "shell_call")]
    ShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamToolSearchCallExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamToolSearchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextInputItemParamToolSearchCallTypeLiteral {
    #[serde(rename = "tool_search_call")]
    ToolSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamImageGenerationActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamImageGenerationBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamImageGenerationComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamImageGenerationInputFidelityLiteral {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamImageGenerationModerationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamImageGenerationOutputFormatLiteral {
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
pub enum GenResponsesResponseContextToolParamImageGenerationQualityLiteral {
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
pub enum GenResponsesResponseContextToolParamImageGenerationSvgReasoningEffortLiteral {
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
pub enum GenResponsesResponseContextToolParamImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamLocalShellTypeLiteral {
    #[serde(rename = "local_shell")]
    LocalShell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamMcpAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamMcpConnectorIdLiteral {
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
pub enum GenResponsesResponseContextToolParamMcpRequireApprovalArm1Literal {
    #[serde(rename = "always")]
    Always,
    #[serde(rename = "never")]
    Never,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseContextToolParamProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreatedEventTypeLiteral {
    #[serde(rename = "response.created")]
    ResponseCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCurrentTimeReminderParamParamTypeLiteral {
    #[serde(rename = "current_time_reminder")]
    CurrentTimeReminder,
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
pub enum GenResponsesResponseCustomToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenResponsesResponseCustomToolCallOutputCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallOutputCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenResponsesResponseCustomToolCallOutputParamTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallOutputTypeLiteral {
    #[serde(rename = "custom_tool_call_output")]
    CustomToolCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCustomToolCallParamTypeLiteral {
    #[serde(rename = "custom_tool_call")]
    CustomToolCall,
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
pub enum GenResponsesResponseFileSearchToolCallParamStatusLiteral {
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
pub enum GenResponsesResponseFileSearchToolCallParamTypeLiteral {
    #[serde(rename = "file_search_call")]
    FileSearchCall,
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
pub enum GenResponsesResponseFormatTextJSONSchemaConfigTypeLiteral {
    #[serde(rename = "json_schema")]
    JsonSchema,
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
pub enum GenResponsesResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral {
    #[serde(rename = "exit")]
    Exit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral {
    #[serde(rename = "timeout")]
    Timeout,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallOutputCallerDirectTypeLiteral {
    #[serde(rename = "direct")]
    Direct,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionShellToolCallOutputCallerProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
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
pub enum GenResponsesResponseFunctionToolCallParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseFunctionToolCallParamTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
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
pub enum GenResponsesResponseFunctionWebSearchParamStatusLiteral {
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
pub enum GenResponsesResponseFunctionWebSearchParamTypeLiteral {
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
pub enum GenResponsesResponseLocalEnvironmentTypeLiteral {
    #[serde(rename = "local")]
    Local,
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
pub enum GenResponsesResponseOutputMessageParamPhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputMessageParamRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputMessageParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputMessageParamTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputRefusalTypeLiteral {
    #[serde(rename = "refusal")]
    Refusal,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseOutputTextTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheDiagnosticsCacheHitTypeLiteral {
    #[serde(rename = "cache_hit")]
    CacheHit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheDiagnosticsCacheMissReasonLiteral {
    #[serde(rename = "model_changed")]
    ModelChanged,
    #[serde(rename = "prompt_cache_key_changed")]
    PromptCacheKeyChanged,
    #[serde(rename = "tools_changed")]
    ToolsChanged,
    #[serde(rename = "text_format_changed")]
    TextFormatChanged,
    #[serde(rename = "reasoning_effort_changed")]
    ReasoningEffortChanged,
    #[serde(rename = "verbosity_changed")]
    VerbosityChanged,
    #[serde(rename = "context_compacted")]
    ContextCompacted,
    #[serde(rename = "input_changed")]
    InputChanged,
    #[serde(rename = "service_tier_changed")]
    ServiceTierChanged,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheDiagnosticsCacheMissTypeLiteral {
    #[serde(rename = "cache_miss")]
    CacheMiss,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFoundTypeLiteral {
    #[serde(rename = "comparison_response_not_found")]
    ComparisonResponseNotFound,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponsePromptCacheDiagnosticsUnavailableTypeLiteral {
    #[serde(rename = "unavailable")]
    Unavailable,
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
pub enum GenResponsesResponseReasoningDeadlineParamParamReasonLiteral {
    #[serde(rename = "activated")]
    Activated,
    #[serde(rename = "turn_start")]
    TurnStart,
    #[serde(rename = "updated")]
    Updated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningDeadlineParamParamTypeLiteral {
    #[serde(rename = "reasoning_deadline")]
    ReasoningDeadline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemParamContentTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemParamSummaryTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseReasoningItemParamTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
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
pub enum GenResponsesResponseTextConfigVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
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
pub enum GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemParamParamExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemParamParamStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseToolSearchOutputItemParamParamTypeLiteral {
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
pub enum GenResponsesToolSearchToolExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolSearchToolParamExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolSearchToolParamTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolSearchToolTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolParamSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolParamSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolParamTypeLiteral {
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
    #[serde(rename = "web_search_preview_2025_03_11")]
    WebSearchPreview20250311,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchPreviewToolParamUserLocationTypeLiteral {
    #[serde(rename = "approximate")]
    Approximate,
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
pub enum GenResponsesWebSearchToolParamSearchContentTypesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchToolParamSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchToolParamTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
    #[serde(rename = "web_search_2025_08_26")]
    WebSearch20250826,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesWebSearchToolParamUserLocationTypeLiteral {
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
pub enum GenSharedComparisonFilterTypeLiteral {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "gt")]
    Gt,
    #[serde(rename = "gte")]
    Gte,
    #[serde(rename = "lt")]
    Lt,
    #[serde(rename = "lte")]
    Lte,
    #[serde(rename = "in")]
    In,
    #[serde(rename = "nin")]
    Nin,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedCompoundFilterTypeLiteral {
    #[serde(rename = "and")]
    And,
    #[serde(rename = "or")]
    Or,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedCustomToolInputFormatGrammarSyntaxLiteral {
    #[serde(rename = "lark")]
    Lark,
    #[serde(rename = "regex")]
    Regex,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedCustomToolInputFormatGrammarTypeLiteral {
    #[serde(rename = "grammar")]
    Grammar,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedCustomToolInputFormatTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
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
pub enum GenSharedReasoningEffortValueLiteral {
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
pub enum GenSharedReasoningExperimentalPersistentDeadlineLiteral {
    #[serde(rename = "24h")]
    Value24h,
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
pub enum GenSharedResponseFormatJSONObjectTypeLiteral {
    #[serde(rename = "json_object")]
    JsonObject,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedResponseFormatTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicResponsesImageDetailLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "original")]
    Original,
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
pub enum GenResponsesContainerAutoNetworkPolicyUnion {
    Alternative1(Box<GenResponsesContainerNetworkPolicyDisabled>),
    Alternative2(Box<GenResponsesContainerNetworkPolicyAllowlist>),
}

impl<'de> Deserialize<'de> for GenResponsesContainerAutoNetworkPolicyUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesContainerNetworkPolicyDisabled>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesContainerNetworkPolicyAllowlist>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesCustomToolFormatUnion {
    Alternative1(Box<GenSharedCustomToolInputFormatText>),
    Alternative2(Box<GenSharedCustomToolInputFormatGrammar>),
}

impl<'de> Deserialize<'de> for GenResponsesCustomToolFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenSharedCustomToolInputFormatText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedCustomToolInputFormatGrammar>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesEasyInputMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesEasyInputMessageContentUnion {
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
pub enum GenResponsesFileSearchToolFiltersValueUnion {
    Alternative1(Box<GenSharedComparisonFilter>),
    Alternative2(Box<GenSharedCompoundFilter>),
}

impl<'de> Deserialize<'de> for GenResponsesFileSearchToolFiltersValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenSharedComparisonFilter>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedCompoundFilter>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesFunctionShellToolEnvironmentValueUnion {
    Alternative1(Box<GenResponsesContainerAuto>),
    Alternative2(Box<GenResponsesLocalEnvironment>),
    Alternative3(Box<GenResponsesContainerReference>),
}

impl<'de> Deserialize<'de> for GenResponsesFunctionShellToolEnvironmentValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesContainerAuto>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesLocalEnvironment>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesContainerReference>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesResponseApplyPatchToolCallCallerValueUnion {
    Alternative1(Box<GenResponsesResponseApplyPatchToolCallCallerDirect>),
    Alternative2(Box<GenResponsesResponseApplyPatchToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseApplyPatchToolCallCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallCallerProgram>>(&value)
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
pub enum GenResponsesResponseApplyPatchToolCallOperationUnion {
    Alternative1(Box<GenResponsesResponseApplyPatchToolCallOperationCreateFile>),
    Alternative2(Box<GenResponsesResponseApplyPatchToolCallOperationDeleteFile>),
    Alternative3(Box<GenResponsesResponseApplyPatchToolCallOperationUpdateFile>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseApplyPatchToolCallOperationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOperationCreateFile>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOperationDeleteFile>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOperationUpdateFile>>(&value)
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
pub enum GenResponsesResponseApplyPatchToolCallOutputCallerValueUnion {
    Alternative1(Box<GenResponsesResponseApplyPatchToolCallOutputCallerDirect>),
    Alternative2(Box<GenResponsesResponseApplyPatchToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseApplyPatchToolCallOutputCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOutputCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOutputCallerProgram>>(&value)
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
pub enum GenResponsesResponseComputerToolCallActionUnion {
    Alternative1(Box<GenResponsesResponseComputerToolCallActionClick>),
    Alternative2(Box<GenResponsesResponseComputerToolCallActionDoubleClick>),
    Alternative3(Box<GenResponsesResponseComputerToolCallActionDrag>),
    Alternative4(Box<GenResponsesResponseComputerToolCallActionKeypress>),
    Alternative5(Box<GenResponsesResponseComputerToolCallActionMove>),
    Alternative6(Box<GenResponsesResponseComputerToolCallActionScreenshot>),
    Alternative7(Box<GenResponsesResponseComputerToolCallActionScroll>),
    Alternative8(Box<GenResponsesResponseComputerToolCallActionType>),
    Alternative9(Box<GenResponsesResponseComputerToolCallActionWait>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseComputerToolCallActionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionClick>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionDoubleClick>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionDrag>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionKeypress>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionMove>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionScreenshot>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionScroll>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionType>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallActionWait>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesResponseConfigurationUpdateItemParamToolsUnion {
    Alternative1(Box<GenResponsesReplaceToolUpdate>),
    Alternative2(Box<GenResponsesIncrementalToolUpdate>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseConfigurationUpdateItemParamToolsUnion {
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

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesResponseConfigurationUpdateItemToolsUnion {
    Alternative1(Box<GenResponsesReplaceToolUpdate>),
    Alternative2(Box<GenResponsesIncrementalToolUpdate>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseConfigurationUpdateItemToolsUnion {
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

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesResponseContentPartAddedEventPartUnion {
    Alternative1(Box<GenResponsesResponseOutputText>),
    Alternative2(Box<GenResponsesResponseOutputRefusal>),
    Alternative3(Box<GenResponsesResponseContentPartAddedEventPartReasoningText>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseContentPartAddedEventPartUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputRefusal>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartAddedEventPartReasoningText>>(&value)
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
pub enum GenResponsesResponseContentPartBufferAudioFormatUnion {
    Alternative1(Box<GenResponsesResponseInputAudioFormatEncodedAudioFormatParam>),
    Alternative2(Box<GenResponsesResponseInputAudioFormatRawAudioFormatParam>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseContentPartBufferAudioFormatUnion {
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
pub enum GenResponsesResponseContentPartDoneEventPartUnion {
    Alternative1(Box<GenResponsesResponseOutputText>),
    Alternative2(Box<GenResponsesResponseOutputRefusal>),
    Alternative3(Box<GenResponsesResponseContentPartDoneEventPartReasoningText>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseContentPartDoneEventPartUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputRefusal>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContentPartDoneEventPartReasoningText>>(&value)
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
pub enum GenResponsesResponseCustomToolCallCallerValueUnion {
    Alternative1(Box<GenResponsesResponseCustomToolCallCallerDirect>),
    Alternative2(Box<GenResponsesResponseCustomToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseCustomToolCallCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallCallerProgram>>(&value)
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
pub enum GenResponsesResponseCustomToolCallItemCallerValueUnion {
    Alternative1(Box<GenResponsesResponseCustomToolCallCallerDirect>),
    Alternative2(Box<GenResponsesResponseCustomToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseCustomToolCallItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallCallerProgram>>(&value)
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
pub enum GenResponsesResponseCustomToolCallOutputCallerValueUnion {
    Alternative1(Box<GenResponsesResponseCustomToolCallOutputCallerDirect>),
    Alternative2(Box<GenResponsesResponseCustomToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseCustomToolCallOutputCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputCallerProgram>>(&value)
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
pub enum GenResponsesResponseCustomToolCallOutputItemCallerValueUnion {
    Alternative1(Box<GenResponsesResponseCustomToolCallOutputCallerDirect>),
    Alternative2(Box<GenResponsesResponseCustomToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseCustomToolCallOutputItemCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputCallerProgram>>(&value)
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
pub enum GenResponsesResponseCustomToolCallOutputParamOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseCustomToolCallOutputParamOutputUnion {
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
pub enum GenResponsesResponseFunctionShellCallOutputContentOutcomeUnion {
    Alternative1(Box<GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeout>),
    Alternative2(Box<GenResponsesResponseFunctionShellCallOutputContentOutcomeExit>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionShellCallOutputContentOutcomeUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeout>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseFunctionShellCallOutputContentOutcomeExit>,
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
pub enum GenResponsesResponseFunctionShellToolCallCallerValueUnion {
    Alternative1(Box<GenResponsesResponseFunctionShellToolCallCallerDirect>),
    Alternative2(Box<GenResponsesResponseFunctionShellToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionShellToolCallCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCallCallerDirect>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCallCallerProgram>>(&value)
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
pub enum GenResponsesResponseFunctionShellToolCallEnvironmentValueUnion {
    Alternative1(Box<GenResponsesResponseLocalEnvironment>),
    Alternative2(Box<GenResponsesResponseContainerReference>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionShellToolCallEnvironmentValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseLocalEnvironment>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseContainerReference>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenResponsesResponseFunctionShellToolCallOutputCallerValueUnion {
    Alternative1(Box<GenResponsesResponseFunctionShellToolCallOutputCallerDirect>),
    Alternative2(Box<GenResponsesResponseFunctionShellToolCallOutputCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionShellToolCallOutputCallerValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseFunctionShellToolCallOutputCallerDirect>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseFunctionShellToolCallOutputCallerProgram>,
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
pub enum GenResponsesResponseFunctionToolCallCallerValueUnion {
    Alternative1(Box<GenResponsesResponseFunctionToolCallCallerDirect>),
    Alternative2(Box<GenResponsesResponseFunctionToolCallCallerProgram>),
}

impl<'de> Deserialize<'de> for GenResponsesResponseFunctionToolCallCallerValueUnion {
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
pub enum GenResponsesResponsePromptCacheDiagnosticsUnion {
    Alternative1(Box<GenResponsesResponsePromptCacheDiagnosticsCacheMiss>),
    Alternative2(Box<GenResponsesResponsePromptCacheDiagnosticsCacheHit>),
    Alternative3(Box<GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound>),
    Alternative4(Box<GenResponsesResponsePromptCacheDiagnosticsUnavailable>),
}

impl<'de> Deserialize<'de> for GenResponsesResponsePromptCacheDiagnosticsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsePromptCacheDiagnosticsCacheMiss>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsePromptCacheDiagnosticsCacheHit>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponsePromptCacheDiagnosticsUnavailable>>(&value)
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
pub enum PublicResponsesComputerActionUnion {
    Alternative1(Box<GenResponsesComputerActionClick>),
    Alternative2(Box<GenResponsesComputerActionDoubleClick>),
    Alternative3(Box<GenResponsesComputerActionDrag>),
    Alternative4(Box<GenResponsesComputerActionKeypress>),
    Alternative5(Box<GenResponsesComputerActionMove>),
    Alternative6(Box<GenResponsesComputerActionScreenshot>),
    Alternative7(Box<GenResponsesComputerActionScroll>),
    Alternative8(Box<GenResponsesComputerActionType>),
    Alternative9(Box<GenResponsesComputerActionWait>),
}

impl<'de> Deserialize<'de> for PublicResponsesComputerActionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionClick>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionDoubleClick>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionDrag>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionKeypress>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionMove>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionScreenshot>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionScroll>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionType>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerActionWait>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesMcpToolCallErrorUnion {
    Alternative1(Box<GenResponsesMcpToolCallErrorMcpProtocolError>),
    Alternative2(Box<GenResponsesMcpToolCallErrorMcpToolExecutionError>),
    Alternative3(Box<GenResponsesMcpToolCallErrorHTTPError>),
}

impl<'de> Deserialize<'de> for PublicResponsesMcpToolCallErrorUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesMcpToolCallErrorMcpProtocolError>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesMcpToolCallErrorMcpToolExecutionError>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesMcpToolCallErrorHTTPError>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesReplayToolUnion {
    Alternative1(Box<GenResponsesFunctionTool>),
    Alternative2(Box<GenResponsesFileSearchTool>),
    Alternative3(Box<GenResponsesComputerTool>),
    Alternative4(Box<GenResponsesComputerUsePreviewTool>),
    Alternative5(Box<GenResponsesWebSearchTool>),
    Alternative6(Box<GenResponsesReplayToolMcp>),
    Alternative7(Box<GenResponsesReplayToolCodeInterpreter>),
    Alternative8(Box<GenResponsesReplayToolProgrammaticToolCalling>),
    Alternative9(Box<GenResponsesReplayToolImageGeneration>),
    Alternative10(Box<GenResponsesReplayToolLocalShell>),
    Alternative11(Box<GenResponsesFunctionShellTool>),
    Alternative12(Box<GenResponsesCustomTool>),
    Alternative13(Box<GenResponsesNamespaceTool>),
    Alternative14(Box<GenResponsesToolSearchTool>),
    Alternative15(Box<GenResponsesWebSearchPreviewTool>),
    Alternative16(Box<GenResponsesApplyPatchTool>),
}

impl<'de> Deserialize<'de> for PublicResponsesReplayToolUnion {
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
        if let Some(v) = TryUnionInput::<Box<GenResponsesReplayToolMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesReplayToolCodeInterpreter>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesReplayToolProgrammaticToolCalling>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesReplayToolImageGeneration>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesReplayToolLocalShell>>(&value) {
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
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseContextInputItemParamUnion {
    Alternative1(Box<GenResponsesEasyInputMessageParam>),
    Alternative2(Box<GenResponsesResponseContextInputItemParamMessage>),
    Alternative3(Box<GenResponsesResponseOutputMessageParam>),
    Alternative4(Box<GenResponsesResponseFileSearchToolCallParam>),
    Alternative5(Box<GenResponsesResponseComputerToolCallParam>),
    Alternative6(Box<GenResponsesResponseContextInputItemParamComputerCallOutput>),
    Alternative7(Box<GenResponsesResponseFunctionWebSearchParam>),
    Alternative8(Box<GenResponsesResponseFunctionToolCallParam>),
    Alternative9(Box<GenResponsesResponseContextInputItemParamFunctionCallOutput>),
    Alternative10(Box<GenResponsesResponseContextInputItemParamToolSearchCall>),
    Alternative11(Box<GenResponsesResponseToolSearchOutputItemParamParam>),
    Alternative12(Box<GenResponsesResponseContextInputItemParamAdditionalTools>),
    Alternative13(Box<GenResponsesResponseConfigurationUpdateItemParamParam>),
    Alternative14(Box<GenResponsesResponseReasoningItemParam>),
    Alternative15(Box<GenResponsesResponseReasoningDeadlineParamParam>),
    Alternative16(Box<GenResponsesResponseCurrentTimeReminderParamParam>),
    Alternative17(Box<GenResponsesResponseClockCallParamParam>),
    Alternative18(Box<GenResponsesResponseClockCallOutputParamParam>),
    Alternative19(Box<GenResponsesResponseCompactionItemParamParam>),
    Alternative20(Box<GenResponsesResponseContextInputItemParamImageGenerationCall>),
    Alternative21(Box<GenResponsesResponseCodeInterpreterToolCallParam>),
    Alternative22(Box<GenResponsesResponseContextInputItemParamLocalShellCall>),
    Alternative23(Box<GenResponsesResponseContextInputItemParamLocalShellCallOutput>),
    Alternative24(Box<GenResponsesResponseContextInputItemParamShellCall>),
    Alternative25(Box<GenResponsesResponseContextInputItemParamShellCallOutput>),
    Alternative26(Box<GenResponsesResponseContextInputItemParamApplyPatchCall>),
    Alternative27(Box<GenResponsesResponseContextInputItemParamApplyPatchCallOutput>),
    Alternative28(Box<GenResponsesResponseContextInputItemParamMcpListTools>),
    Alternative29(Box<GenResponsesResponseContextInputItemParamMcpApprovalRequest>),
    Alternative30(Box<GenResponsesResponseContextInputItemParamMcpApprovalResponse>),
    Alternative31(Box<GenResponsesResponseContextInputItemParamMcpCall>),
    Alternative32(Box<GenResponsesResponseCustomToolCallOutputParam>),
    Alternative33(Box<GenResponsesResponseCustomToolCallParam>),
    Alternative34(Box<GenResponsesResponseContextInputItemParamCompactionTrigger>),
    Alternative35(Box<GenResponsesResponseContextInputItemParamItemReference>),
    Alternative36(Box<GenResponsesResponseContextInputItemParamProgram>),
    Alternative37(Box<GenResponsesResponseContextInputItemParamProgramOutput>),
    Alternative38(Box<GenResponsesResponseContextInputItemParamCustomToolCallOutput>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseContextInputItemParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesEasyInputMessageParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamMessage>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseOutputMessageParam>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFileSearchToolCallParam>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseComputerToolCallParam>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamComputerCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionWebSearchParam>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionToolCallParam>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamFunctionCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamToolSearchCall>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseToolSearchOutputItemParamParam>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamAdditionalTools>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseConfigurationUpdateItemParamParam>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningItemParam>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseReasoningDeadlineParamParam>>(&value)
        {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCurrentTimeReminderParamParam>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCallParamParam>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseClockCallOutputParamParam>>(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompactionItemParamParam>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamImageGenerationCall>,
        >(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCodeInterpreterToolCallParam>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamLocalShellCall>>(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamLocalShellCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamShellCall>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamApplyPatchCall>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamApplyPatchCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamMcpListTools>>(&value)
        {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamMcpApprovalRequest>,
        >(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamMcpApprovalResponse>,
        >(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamMcpCall>>(&value)
        {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputParam>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallParam>>(&value) {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamCompactionTrigger>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamItemReference>>(&value)
        {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamProgram>>(&value)
        {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextInputItemParamProgramOutput>>(&value)
        {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextInputItemParamCustomToolCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative38(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseContextToolParamUnion {
    Alternative1(Box<GenResponsesFunctionToolParam>),
    Alternative2(Box<GenResponsesFileSearchToolParam>),
    Alternative3(Box<GenResponsesComputerToolParam>),
    Alternative4(Box<GenResponsesComputerUsePreviewToolParam>),
    Alternative5(Box<GenResponsesWebSearchToolParam>),
    Alternative6(Box<GenResponsesResponseContextToolParamMcp>),
    Alternative7(Box<GenResponsesResponseContextToolParamCodeInterpreter>),
    Alternative8(Box<GenResponsesClockToolParam>),
    Alternative9(Box<GenResponsesResponseContextToolParamProgrammaticToolCalling>),
    Alternative10(Box<GenResponsesResponseContextToolParamImageGeneration>),
    Alternative11(Box<GenResponsesResponseContextToolParamLocalShell>),
    Alternative12(Box<GenResponsesFunctionShellToolParam>),
    Alternative13(Box<GenResponsesCustomToolParam>),
    Alternative14(Box<GenResponsesNamespaceToolParam>),
    Alternative15(Box<GenResponsesToolSearchToolParam>),
    Alternative16(Box<GenResponsesWebSearchPreviewToolParam>),
    Alternative17(Box<GenResponsesApplyPatchToolParam>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseContextToolParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesFunctionToolParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesFileSearchToolParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerToolParam>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesComputerUsePreviewToolParam>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesWebSearchToolParam>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseContextToolParamMcp>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextToolParamCodeInterpreter>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesClockToolParam>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenResponsesResponseContextToolParamProgrammaticToolCalling>,
        >(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextToolParamImageGeneration>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseContextToolParamLocalShell>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesFunctionShellToolParam>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesCustomToolParam>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesNamespaceToolParam>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesToolSearchToolParam>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesWebSearchPreviewToolParam>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesApplyPatchToolParam>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseFormatTextConfigUnion {
    Alternative1(Box<GenSharedResponseFormatText>),
    Alternative2(Box<GenResponsesResponseFormatTextJSONSchemaConfig>),
    Alternative3(Box<GenSharedResponseFormatJSONObject>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseFormatTextConfigUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenSharedResponseFormatText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFormatTextJSONSchemaConfig>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedResponseFormatJSONObject>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicResponsesResponseFunctionCallOutputItemUnion {
    Alternative1(Box<GenResponsesResponseInputTextContent>),
    Alternative2(Box<GenResponsesResponseInputImageContent>),
    Alternative3(Box<GenResponsesResponseInputFileContent>),
    Alternative4(Box<GenResponsesResponseToolAudio>),
}

impl<'de> Deserialize<'de> for PublicResponsesResponseFunctionCallOutputItemUnion {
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
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolAudio>>(&value) {
            return Ok(Self::Alternative4(v));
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesApplyPatchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesApplyPatchToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesApplyPatchToolParamAllowedCallersItemLiteral>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesClockTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesClockToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesClockToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesClockToolParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesCompactedResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenResponsesCompactedResponseObjectLiteral,
    pub output: Vec<Value>,
    pub usage: Box<GenResponsesResponseUsage>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub image: Optional<Box<GenResponsesCompactedResponseImage>>,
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
    pub serviceTier: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesCompactedResponseImage {
    #[serde(rename = "context_compression")]
    pub contextCompression: GenResponsesCompactedResponseImageContextCompressionLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionClick {
    pub button: GenResponsesComputerActionClickButtonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionClickTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionDoubleClick {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionDoubleClickTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionDrag {
    pub path: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionDragTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionKeypress {
    pub keys: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionKeypressTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionMove {
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionMoveTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionScreenshot {
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionScreenshotTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionScroll {
    #[serde(rename = "scroll_x")]
    pub scrollX: i64,
    #[serde(rename = "scroll_y")]
    pub scrollY: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionScrollTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionType {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionTypeTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesComputerActionWait {
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerActionWaitTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesComputerToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerToolParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesComputerUsePreviewToolParam {
    #[serde(rename = "display_height")]
    pub displayHeight: i64,
    #[serde(rename = "display_width")]
    pub displayWidth: i64,
    pub environment: GenResponsesComputerUsePreviewToolParamEnvironmentLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesComputerUsePreviewToolParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesContainerAuto {
    #[serde(rename = "type")]
    pub wireType: GenResponsesContainerAutoTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_ids"
    )]
    pub fileIds: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "memory_limit"
    )]
    pub memoryLimit: Optional<GenResponsesContainerAutoMemoryLimitLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "network_policy"
    )]
    pub networkPolicy: Optional<GenResponsesContainerAutoNetworkPolicyUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesContainerNetworkPolicyAllowlist {
    #[serde(rename = "allowed_domains")]
    pub allowedDomains: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesContainerNetworkPolicyAllowlistTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "domain_secrets"
    )]
    pub domainSecrets: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesContainerNetworkPolicyDisabled {
    #[serde(rename = "type")]
    pub wireType: GenResponsesContainerNetworkPolicyDisabledTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesContainerNetworkPolicyDomainSecret {
    pub domain: String,
    pub name: String,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesContainerReference {
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesContainerReferenceTypeLiteral,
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
    pub format: Optional<GenResponsesCustomToolFormatUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesCustomToolParam {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "async"
    )]
    pub wireAsync: Omittable<bool>,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesCustomToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesCustomToolParamAllowedCallersItemLiteral>>,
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
    pub content: GenResponsesEasyInputMessageContentUnion,
    pub role: GenResponsesEasyInputMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenResponsesEasyInputMessagePhaseLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesEasyInputMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesEasyInputMessageParam {
    pub content: Value,
    pub role: GenResponsesEasyInputMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenResponsesEasyInputMessageParamPhaseLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenResponsesEasyInputMessageParamTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesFileSearchTool {
    #[serde(rename = "type")]
    pub wireType: GenResponsesFileSearchToolTypeLiteral,
    #[serde(rename = "vector_store_ids")]
    pub vectorStoreIds: Vec<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Option<GenResponsesFileSearchToolFiltersValueUnion>>,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesFileSearchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesFileSearchToolParamTypeLiteral,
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
    pub rankingOptions: Omittable<Box<GenResponsesFileSearchToolParamRankingOptions>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesFileSearchToolParamRankingOptions {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "hybrid_search"
    )]
    pub hybridSearch: Omittable<Box<GenResponsesFileSearchToolParamRankingOptionsHybridSearch>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ranker: Omittable<GenResponsesFileSearchToolParamRankingOptionsRankerLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "score_threshold"
    )]
    pub scoreThreshold: Omittable<f64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesFileSearchToolParamRankingOptionsHybridSearch {
    #[serde(rename = "embedding_weight")]
    pub embeddingWeight: f64,
    #[serde(rename = "text_weight")]
    pub textWeight: f64,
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
    pub environment: Optional<Option<GenResponsesFunctionShellToolEnvironmentValueUnion>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesFunctionShellToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesFunctionShellToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesFunctionShellToolParamAllowedCallersItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Value>,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesFunctionToolParam {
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
    pub wireType: GenResponsesFunctionToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesFunctionToolParamAllowedCallersItemLiteral>>,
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
pub struct GenResponsesInlineSkill {
    pub description: String,
    pub name: String,
    pub source: Box<GenResponsesInlineSkillSource>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesInlineSkillTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesInlineSkillSource {
    pub data: String,
    #[serde(rename = "media_type")]
    pub mediaType: GenResponsesInlineSkillSourceMediaTypeLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesInlineSkillSourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesInputTokenCountResponse {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    pub object: GenResponsesInputTokenCountResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesLocalEnvironment {
    #[serde(rename = "type")]
    pub wireType: GenResponsesLocalEnvironmentTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesLocalSkill {
    pub description: String,
    pub name: String,
    pub path: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesMcpToolCallErrorHTTPError {
    pub code: i64,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesMcpToolCallErrorHTTPErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesMcpToolCallErrorMcpProtocolError {
    pub code: i64,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesMcpToolCallErrorMcpProtocolErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesMcpToolCallErrorMcpToolExecutionError {
    pub content: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesMcpToolCallErrorMcpToolExecutionErrorTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesNamespaceToolParam {
    pub description: String,
    pub name: String,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesNamespaceToolParamTypeLiteral,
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
pub struct GenResponsesReplayToolCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesReplayToolCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenResponsesReplayToolCodeInterpreterAllowedCallersItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesReplayToolImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenResponsesReplayToolImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenResponsesReplayToolImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenResponsesReplayToolImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<GenResponsesReplayToolImageGenerationComplexityLiteral>,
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
    pub inputFidelity: Optional<GenResponsesReplayToolImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask: Optional<Box<GenResponsesReplayToolImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<GenResponsesReplayToolImageGenerationModerationLiteral>,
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
    pub outputFormat: Optional<GenResponsesReplayToolImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenResponsesReplayToolImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<Box<GenResponsesReplayToolImageGenerationSvg>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesReplayToolImageGenerationInputImageMask {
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
pub struct GenResponsesReplayToolImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesReplayToolLocalShell {
    #[serde(rename = "type")]
    pub wireType: GenResponsesReplayToolLocalShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesReplayToolMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesReplayToolMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers: Optional<Vec<GenResponsesReplayToolMcpAllowedCallersItemLiteral>>,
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
    pub connectorId: Optional<GenResponsesReplayToolMcpConnectorIdLiteral>,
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
pub struct GenResponsesReplayToolProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenResponsesReplayToolProgrammaticToolCallingTypeLiteral,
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
    pub promptCacheDiagnostics: Optional<GenResponsesResponsePromptCacheDiagnosticsUnion>,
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
    pub operation: GenResponsesResponseApplyPatchToolCallOperationUnion,
    pub status: GenResponsesResponseApplyPatchToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenResponsesResponseApplyPatchToolCallCallerValueUnion>>,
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
pub struct GenResponsesResponseApplyPatchToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseApplyPatchToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallCallerProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseApplyPatchToolCallOperationCreateFile {
    pub diff: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallOperationCreateFileTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseApplyPatchToolCallOperationDeleteFile {
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallOperationDeleteFileTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseApplyPatchToolCallOperationUpdateFile {
    pub diff: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallOperationUpdateFileTypeLiteral,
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
    pub caller: Optional<Option<GenResponsesResponseApplyPatchToolCallOutputCallerValueUnion>>,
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
pub struct GenResponsesResponseApplyPatchToolCallOutputCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallOutputCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseApplyPatchToolCallOutputCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseApplyPatchToolCallOutputCallerProgramTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseClockCallOutputParamParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseClockCallOutputParamParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseClockCallParamParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseClockCallParamParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseCodeInterpreterToolCallParam {
    pub id: String,
    pub code: RequiredNullable<String>,
    #[serde(rename = "container_id")]
    pub containerId: String,
    pub outputs: RequiredNullable<Vec<Value>>,
    pub status: GenResponsesResponseCodeInterpreterToolCallParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCodeInterpreterToolCallParamTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseCompactionItemParamParam {
    #[serde(rename = "encrypted_content")]
    pub encryptedContent: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCompactionItemParamParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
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
    pub action: Optional<GenResponsesResponseComputerToolCallActionUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub actions: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionClick {
    pub button: GenResponsesResponseComputerToolCallActionClickButtonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionClickTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionDoubleClick {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionDoubleClickTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionDrag {
    pub path: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionDragTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionKeypress {
    pub keys: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionKeypressTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionMove {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionMoveTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionScreenshot {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionScreenshotTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionScroll {
    #[serde(rename = "scroll_x")]
    pub scrollX: i64,
    #[serde(rename = "scroll_y")]
    pub scrollY: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionScrollTypeLiteral,
    pub x: i64,
    pub y: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub keys: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionType {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionTypeTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseComputerToolCallActionWait {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallActionWaitTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseComputerToolCallOutputScreenshotParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallOutputScreenshotParamTypeLiteral,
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
pub struct GenResponsesResponseComputerToolCallParam {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "pending_safety_checks")]
    pub pendingSafetyChecks: Vec<Box<GenResponsesResponseComputerToolCallParamPendingSafetyCheck>>,
    pub status: GenResponsesResponseComputerToolCallParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseComputerToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub action: Omittable<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub actions: Omittable<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseComputerToolCallParamPendingSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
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
    pub tools: Optional<GenResponsesResponseConfigurationUpdateItemToolsUnion>,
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
    pub tools: Optional<GenResponsesResponseConfigurationUpdateItemParamToolsUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseConfigurationUpdateItemParamParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseConfigurationUpdateItemParamParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub reasoning: Omittable<Box<GenResponsesResponseConfigurationUpdateItemParamParamReasoning>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub text: Omittable<Box<GenResponsesResponseConfigurationUpdateItemParamParamText>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub tools: Omittable<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseConfigurationUpdateItemParamParamReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub experimental:
        Omittable<Box<GenResponsesResponseConfigurationUpdateItemParamParamReasoningExperimental>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseConfigurationUpdateItemParamParamReasoningExperimental {
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub persistent: Omittable<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseConfigurationUpdateItemParamParamText {
    pub format: Value,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemParamReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<
        Option<GenResponsesResponseConfigurationUpdateItemParamReasoningEffortValueLiteral>,
    >,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental:
        Optional<Box<GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub persistent: Optional<
        Box<GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistent>,
    >,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistent {
    pub deadline: GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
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
    pub effort:
        Optional<Option<GenResponsesResponseConfigurationUpdateItemReasoningEffortValueLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental:
        Optional<Box<GenResponsesResponseConfigurationUpdateItemReasoningExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemReasoningExperimental {
    pub persistent: Box<GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistent>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistent {
    pub deadline:
        GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral,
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
pub struct GenResponsesResponseContainerReference {
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContainerReferenceTypeLiteral,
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
    pub part: GenResponsesResponseContentPartAddedEventPartUnion,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartAddedEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseContentPartAddedEventPartReasoningText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartAddedEventPartReasoningTextTypeLiteral,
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
    pub format: GenResponsesResponseContentPartBufferAudioFormatUnion,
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
pub struct GenResponsesResponseContentPartBufferReference {
    #[serde(rename = "buffer_id")]
    pub bufferId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartBufferReferenceTypeLiteral,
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
    pub part: GenResponsesResponseContentPartDoneEventPartUnion,
    #[serde(rename = "sequence_number")]
    pub sequenceNumber: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartDoneEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseContentPartDoneEventPartReasoningText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContentPartDoneEventPartReasoningTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamAdditionalTools {
    pub role: GenResponsesResponseContextInputItemParamAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamAdditionalToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamApplyPatchCall {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub operation: Value,
    pub status: GenResponsesResponseContextInputItemParamApplyPatchCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamApplyPatchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamApplyPatchCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseContextInputItemParamApplyPatchCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamApplyPatchCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamCompactionTrigger {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamCompactionTriggerTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamComputerCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Box<GenResponsesResponseComputerToolCallOutputScreenshotParam>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamComputerCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledged_safety_checks"
    )]
    pub acknowledgedSafetyChecks: Optional<
        Vec<
            Box<GenResponsesResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck>,
        >,
    >,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseContextInputItemParamComputerCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamCustomToolCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamCustomToolCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status:
        Optional<GenResponsesResponseContextInputItemParamCustomToolCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamFunctionCallOutput {
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamFunctionCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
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
    pub status: Optional<GenResponsesResponseContextInputItemParamFunctionCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamImageGenerationCall {
    pub id: String,
    pub result: RequiredNullable<String>,
    pub status: GenResponsesResponseContextInputItemParamImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenResponsesResponseContextInputItemParamImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background:
        Optional<GenResponsesResponseContextInputItemParamImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub error: Omittable<Box<GenResponsesResponseContextInputItemParamImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat:
        Optional<GenResponsesResponseContextInputItemParamImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality:
        Optional<GenResponsesResponseContextInputItemParamImageGenerationCallQualityLiteral>,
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
        Omittable<Box<GenResponsesResponseContextInputItemParamImageGenerationCallSvgUsage>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamImageGenerationCallError {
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
        Box<GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetails>,
    >,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage: GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamImageGenerationCallSvgUsage {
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
pub struct GenResponsesResponseContextInputItemParamItemReference {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenResponsesResponseContextInputItemParamItemReferenceTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamLocalShellCall {
    pub id: String,
    pub action: Box<GenResponsesResponseContextInputItemParamLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenResponsesResponseContextInputItemParamLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamLocalShellCallTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamLocalShellCallActionTypeLiteral,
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
pub struct GenResponsesResponseContextInputItemParamLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status:
        Optional<GenResponsesResponseContextInputItemParamLocalShellCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamMcpApprovalRequestTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamMcpApprovalResponse {
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamMcpCallTypeLiteral,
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
    pub status: Omittable<GenResponsesResponseContextInputItemParamMcpCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenResponsesResponseContextInputItemParamMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamMcpListToolsTool {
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
pub struct GenResponsesResponseContextInputItemParamMessage {
    pub content: Vec<Value>,
    pub role: GenResponsesResponseContextInputItemParamMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenResponsesResponseContextInputItemParamMessageStatusLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenResponsesResponseContextInputItemParamMessageTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamProgramTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenResponsesResponseContextInputItemParamProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamProgramOutputTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamShellCall {
    pub action: Box<GenResponsesResponseContextInputItemParamShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseContextInputItemParamShellCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamShellCallAction {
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
pub struct GenResponsesResponseContextInputItemParamShellCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenResponsesResponseFunctionShellCallOutputContentParam>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_length"
    )]
    pub maxOutputLength: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseContextInputItemParamShellCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextInputItemParamToolSearchCall {
    pub arguments: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextInputItemParamToolSearchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub execution:
        Omittable<GenResponsesResponseContextInputItemParamToolSearchCallExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseContextInputItemParamToolSearchCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextToolParamCodeInterpreter {
    pub container: Value,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextToolParamCodeInterpreterTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenResponsesResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextToolParamImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextToolParamImageGenerationTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub action: Omittable<GenResponsesResponseContextToolParamImageGenerationActionLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub background: Omittable<GenResponsesResponseContextToolParamImageGenerationBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub complexity: Omittable<GenResponsesResponseContextToolParamImageGenerationComplexityLiteral>,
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
        Optional<GenResponsesResponseContextToolParamImageGenerationInputFidelityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "input_image_mask"
    )]
    pub inputImageMask:
        Omittable<Box<GenResponsesResponseContextToolParamImageGenerationInputImageMask>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub model: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub moderation: Omittable<GenResponsesResponseContextToolParamImageGenerationModerationLiteral>,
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
        Omittable<GenResponsesResponseContextToolParamImageGenerationOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Omittable<i64>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub quality: Omittable<GenResponsesResponseContextToolParamImageGenerationQualityLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub size: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub svg: Omittable<Box<GenResponsesResponseContextToolParamImageGenerationSvg>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextToolParamImageGenerationInputImageMask {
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
pub struct GenResponsesResponseContextToolParamImageGenerationSvg {
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub model: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenResponsesResponseContextToolParamImageGenerationSvgReasoning>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextToolParamImageGenerationSvgReasoning {
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub effort:
        Omittable<GenResponsesResponseContextToolParamImageGenerationSvgReasoningEffortLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextToolParamLocalShell {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextToolParamLocalShellTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseContextToolParamMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextToolParamMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_callers"
    )]
    pub allowedCallers:
        Optional<Vec<GenResponsesResponseContextToolParamMcpAllowedCallersItemLiteral>>,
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
    pub connectorId: Omittable<GenResponsesResponseContextToolParamMcpConnectorIdLiteral>,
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
pub struct GenResponsesResponseContextToolParamProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseContextToolParamProgrammaticToolCallingTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConversation {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConversationParam {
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseCurrentTimeReminderParamParam {
    pub id: String,
    #[serde(rename = "current_time")]
    pub currentTime: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCurrentTimeReminderParamParamTypeLiteral,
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
    pub caller: Optional<Option<GenResponsesResponseCustomToolCallCallerValueUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub namespace: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallCallerProgramTypeLiteral,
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
    pub caller: Optional<Option<GenResponsesResponseCustomToolCallItemCallerValueUnion>>,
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
    pub caller: Optional<Option<GenResponsesResponseCustomToolCallOutputCallerValueUnion>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCallOutputCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallOutputCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCustomToolCallOutputCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallOutputCallerProgramTypeLiteral,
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
    pub caller: Optional<Option<GenResponsesResponseCustomToolCallOutputItemCallerValueUnion>>,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseCustomToolCallOutputParam {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: GenResponsesResponseCustomToolCallOutputParamOutputUnion,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseCustomToolCallOutputParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseCustomToolCallParam {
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
    pub wireType: GenResponsesResponseCustomToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub namespace: Omittable<String>,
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
    pub steer: Optional<Box<GenResponsesResponseErrorMisalignmentSteer>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseErrorMisalignmentSteer {
    pub message: String,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseFileSearchToolCallParam {
    pub id: String,
    pub queries: Vec<String>,
    pub status: GenResponsesResponseFileSearchToolCallParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFileSearchToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Box<GenResponsesResponseFileSearchToolCallParamResult>>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseFileSearchToolCallParamResult {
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
pub struct GenResponsesResponseFormatTextJSONSchemaConfig {
    pub name: String,
    pub schema: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFormatTextJSONSchemaConfigTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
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
    pub outcome: GenResponsesResponseFunctionShellCallOutputContentOutcomeUnion,
    pub stderr: String,
    pub stdout: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionShellCallOutputContentOutcomeExit {
    #[serde(rename = "exit_code")]
    pub exitCode: i64,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeout {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseFunctionShellCallOutputContentParam {
    pub outcome: Value,
    pub stderr: String,
    pub stdout: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionShellToolCall {
    pub id: String,
    pub action: Box<GenResponsesResponseFunctionShellToolCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment:
        Optional<Option<GenResponsesResponseFunctionShellToolCallEnvironmentValueUnion>>,
    pub status: GenResponsesResponseFunctionShellToolCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellToolCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Option<GenResponsesResponseFunctionShellToolCallCallerValueUnion>>,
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
pub struct GenResponsesResponseFunctionShellToolCallCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellToolCallCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionShellToolCallCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellToolCallCallerProgramTypeLiteral,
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
    pub caller: Optional<Option<GenResponsesResponseFunctionShellToolCallOutputCallerValueUnion>>,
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
pub struct GenResponsesResponseFunctionShellToolCallOutputCallerDirect {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellToolCallOutputCallerDirectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseFunctionShellToolCallOutputCallerProgram {
    #[serde(rename = "caller_id")]
    pub callerId: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionShellToolCallOutputCallerProgramTypeLiteral,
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
    pub caller: Optional<Option<GenResponsesResponseFunctionToolCallCallerValueUnion>>,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseFunctionToolCallParam {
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
    pub wireType: GenResponsesResponseFunctionToolCallParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub id: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub namespace: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenResponsesResponseFunctionToolCallParamStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseFunctionWebSearchParam {
    pub id: String,
    pub action: Value,
    pub status: GenResponsesResponseFunctionWebSearchParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseFunctionWebSearchParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Value>>,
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
pub struct GenResponsesResponseInputImageContent {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseInputImageContentTypeLiteral,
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
pub struct GenResponsesResponseLocalEnvironment {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseLocalEnvironmentTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseOutputMessageParam {
    pub id: String,
    pub content: Vec<Value>,
    pub role: GenResponsesResponseOutputMessageParamRoleLiteral,
    pub status: GenResponsesResponseOutputMessageParamStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseOutputMessageParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenResponsesResponseOutputMessageParamPhaseLiteral>,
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
    pub logprobs: Optional<Vec<Value>>,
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
pub struct GenResponsesResponsePromptCacheDiagnosticsCacheHit {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsePromptCacheDiagnosticsCacheHitTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsePromptCacheDiagnosticsCacheMiss {
    #[serde(rename = "cache_missed_tokens")]
    pub cacheMissedTokens: i64,
    pub reason: GenResponsesResponsePromptCacheDiagnosticsCacheMissReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsePromptCacheDiagnosticsCacheMissTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "comparison_reusable_tokens"
    )]
    pub comparisonReusableTokens: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFoundTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponsePromptCacheDiagnosticsUnavailable {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponsePromptCacheDiagnosticsUnavailableTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseReasoningDeadlineParamParam {
    pub id: String,
    pub deadline: String,
    pub reason: GenResponsesResponseReasoningDeadlineParamParamReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningDeadlineParamParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseReasoningItemParam {
    pub id: String,
    pub summary: Vec<Box<GenResponsesResponseReasoningItemParamSummary>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningItemParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub content: Omittable<Vec<Box<GenResponsesResponseReasoningItemParamContent>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "encrypted_content"
    )]
    pub encryptedContent: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenResponsesResponseReasoningItemParamStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseReasoningItemParamContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningItemParamContentTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseReasoningItemParamSummary {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningItemParamSummaryTypeLiteral,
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
pub struct GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesResponseToolSearchOutputItemParamParam {
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseToolSearchOutputItemParamParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "call_id"
    )]
    pub callId: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub execution: Omittable<GenResponsesResponseToolSearchOutputItemParamParamExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenResponsesResponseToolSearchOutputItemParamParamStatusLiteral>,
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
    pub inputTokensDetails: Box<GenResponsesResponseToolUsageImageGenInputTokensDetails>,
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
    pub cachedTokensDetails:
        Optional<Box<GenResponsesResponseToolUsageImageGenCachedTokensDetails>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_tokens_details"
    )]
    pub outputTokensDetails:
        Optional<Box<GenResponsesResponseToolUsageImageGenOutputTokensDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolUsageImageGenCachedTokensDetails {
    #[serde(rename = "cached_image_tokens")]
    pub cachedImageTokens: i64,
    #[serde(rename = "cached_text_tokens")]
    pub cachedTextTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolUsageImageGenInputTokensDetails {
    #[serde(rename = "image_tokens")]
    pub imageTokens: i64,
    #[serde(rename = "text_tokens")]
    pub textTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolUsageImageGenOutputTokensDetails {
    #[serde(rename = "image_tokens")]
    pub imageTokens: i64,
    #[serde(rename = "text_tokens")]
    pub textTokens: i64,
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
    pub cacheWriteTokensDetails:
        Optional<Box<GenResponsesResponseUsageInputTokensDetailsCacheWriteTokensDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseUsageInputTokensDetailsCacheWriteTokensDetails {
    #[serde(rename = "ttl_12h_tokens")]
    pub ttl12hTokens: i64,
    #[serde(rename = "ttl_30m_tokens")]
    pub ttl30mTokens: i64,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesToolSearchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolSearchToolParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub execution: Omittable<GenResponsesToolSearchToolParamExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<Value>,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesWebSearchPreviewToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesWebSearchPreviewToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes:
        Omittable<Vec<GenResponsesWebSearchPreviewToolParamSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Omittable<GenResponsesWebSearchPreviewToolParamSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenResponsesWebSearchPreviewToolParamUserLocation>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesWebSearchPreviewToolParamUserLocation {
    #[serde(rename = "type")]
    pub wireType: GenResponsesWebSearchPreviewToolParamUserLocationTypeLiteral,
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
#[serde(deny_unknown_fields)]
pub struct GenResponsesWebSearchToolParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesWebSearchToolParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "external_web_access"
    )]
    pub externalWebAccess: Omittable<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Box<GenResponsesWebSearchToolParamFilters>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "image_settings"
    )]
    pub imageSettings: Omittable<Box<GenResponsesWebSearchToolParamImageSettings>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_content_types"
    )]
    pub searchContentTypes:
        Omittable<Vec<GenResponsesWebSearchToolParamSearchContentTypesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "search_context_size"
    )]
    pub searchContextSize: Omittable<GenResponsesWebSearchToolParamSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenResponsesWebSearchToolParamUserLocation>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesWebSearchToolParamFilters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_domains"
    )]
    pub allowedDomains: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenResponsesWebSearchToolParamImageSettings {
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
pub struct GenResponsesWebSearchToolParamUserLocation {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub city: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub country: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub region: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub timezone: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenResponsesWebSearchToolParamUserLocationTypeLiteral>,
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
pub struct GenSharedComparisonFilter {
    pub key: String,
    #[serde(rename = "type")]
    pub wireType: GenSharedComparisonFilterTypeLiteral,
    pub value: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedCompoundFilter {
    pub filters: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenSharedCompoundFilterTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedCustomToolInputFormatGrammar {
    pub definition: String,
    pub syntax: GenSharedCustomToolInputFormatGrammarSyntaxLiteral,
    #[serde(rename = "type")]
    pub wireType: GenSharedCustomToolInputFormatGrammarTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedCustomToolInputFormatText {
    #[serde(rename = "type")]
    pub wireType: GenSharedCustomToolInputFormatTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenSharedReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<Option<GenSharedReasoningEffortValueLiteral>>,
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
    pub persistent: Optional<Box<GenSharedReasoningExperimentalPersistent>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedReasoningExperimentalPersistent {
    pub deadline: GenSharedReasoningExperimentalPersistentDeadlineLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedResponseFormatJSONObject {
    #[serde(rename = "type")]
    pub wireType: GenSharedResponseFormatJSONObjectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedResponseFormatText {
    #[serde(rename = "type")]
    pub wireType: GenSharedResponseFormatTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicResponsesComputerAction = PublicResponsesComputerActionUnion;
pub type PublicResponsesComputerActionList = Vec<Value>;
pub type PublicResponsesImageDetail = PublicResponsesImageDetailLiteral;
pub type PublicResponsesMcpToolCallError = PublicResponsesMcpToolCallErrorUnion;
pub type PublicResponsesReplayTool = PublicResponsesReplayToolUnion;
pub type PublicResponsesResponseContextInputItemParam =
    PublicResponsesResponseContextInputItemParamUnion;
pub type PublicResponsesResponseContextToolParam = PublicResponsesResponseContextToolParamUnion;
pub type PublicResponsesResponseFormatTextConfig = PublicResponsesResponseFormatTextConfigUnion;
pub type PublicResponsesResponseFunctionCallOutputItem =
    PublicResponsesResponseFunctionCallOutputItemUnion;
pub type PublicResponsesResponseFunctionCallOutputItemList = Vec<Value>;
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
impl std::fmt::Debug for GenResponsesApplyPatchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesApplyPatchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesApplyPatchToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesApplyPatchToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesApplyPatchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesApplyPatchToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesClockToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesClockToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesClockToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesClockToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesClockToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesClockToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactedResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactedResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactedResponseImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactedResponseImage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactedResponseImageContextCompressionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactedResponseImageContextCompressionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactedResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactedResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionClick {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionClick { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionClickButtonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionClickButtonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionClickTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionClickTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionDoubleClick {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionDoubleClick { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionDoubleClickTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionDoubleClickTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionDrag {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionDrag { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionDragTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionDragTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionKeypress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionKeypress { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionKeypressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionKeypressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionMove {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionMove { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionMoveTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionMoveTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionScreenshot {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionScreenshot { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionScreenshotTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionScreenshotTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionScroll {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionScroll { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionScrollTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionScrollTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionType {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionType { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionTypeTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionTypeTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionWait {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionWait { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerActionWaitTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerActionWaitTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesComputerUsePreviewToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerUsePreviewToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerUsePreviewToolParamEnvironmentLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerUsePreviewToolParamEnvironmentLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerUsePreviewToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerUsePreviewToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesComputerUsePreviewToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesComputerUsePreviewToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerAuto {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerAuto { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerAutoMemoryLimitLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerAutoMemoryLimitLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerAutoNetworkPolicyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerAutoNetworkPolicyUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerAutoTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerAutoTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerNetworkPolicyAllowlist {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerNetworkPolicyAllowlist { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerNetworkPolicyAllowlistTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerNetworkPolicyAllowlistTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerNetworkPolicyDisabled {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerNetworkPolicyDisabled { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerNetworkPolicyDisabledTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerNetworkPolicyDisabledTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerNetworkPolicyDomainSecret {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerNetworkPolicyDomainSecret { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesContainerReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesContainerReferenceTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesCustomToolFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolFormatUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCustomToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCustomToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesEasyInputMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesEasyInputMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesEasyInputMessageParamPhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessageParamPhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesEasyInputMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesEasyInputMessageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesEasyInputMessageParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesFileSearchToolFiltersValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolFiltersValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolParamRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolParamRankingOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolParamRankingOptionsHybridSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolParamRankingOptionsHybridSearch { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolParamRankingOptionsRankerLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolParamRankingOptionsRankerLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFileSearchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFileSearchToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesFunctionShellToolEnvironmentValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionShellToolEnvironmentValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionShellToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionShellToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionShellToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionShellToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionShellToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionShellToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesFunctionToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionToolParamAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionToolParamAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesFunctionToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesFunctionToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesInlineSkill {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInlineSkill { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInlineSkillSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInlineSkillSource { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInlineSkillSourceMediaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInlineSkillSourceMediaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInlineSkillSourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInlineSkillSourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInlineSkillTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInlineSkillTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokenCountResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokenCountResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesLocalEnvironment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesLocalEnvironment { .. }")
    }
}
impl std::fmt::Debug for GenResponsesLocalEnvironmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesLocalEnvironmentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesLocalSkill {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesLocalSkill { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolCallErrorHTTPError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolCallErrorHTTPError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolCallErrorHTTPErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolCallErrorHTTPErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolCallErrorMcpProtocolError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolCallErrorMcpProtocolError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolCallErrorMcpProtocolErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolCallErrorMcpProtocolErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolCallErrorMcpToolExecutionError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolCallErrorMcpToolExecutionError { .. }")
    }
}
impl std::fmt::Debug for GenResponsesMcpToolCallErrorMcpToolExecutionErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesMcpToolCallErrorMcpToolExecutionErrorTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesNamespaceToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesNamespaceToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesNamespaceToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesNamespaceToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesReplayToolCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolCodeInterpreterAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolCodeInterpreterAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationInputFidelityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolLocalShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolLocalShell { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolLocalShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolLocalShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolMcp { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenResponsesReplayToolProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesReplayToolProgrammaticToolCallingTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOperationCreateFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOperationCreateFile { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOperationCreateFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOperationCreateFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOperationDeleteFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOperationDeleteFile { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOperationDeleteFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOperationDeleteFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOperationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOperationUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOperationUpdateFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOperationUpdateFile { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOperationUpdateFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOperationUpdateFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutputCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutputCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutputCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutputCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutputCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutputCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutputCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutputCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseApplyPatchToolCallOutputCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseApplyPatchToolCallOutputCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseClockCallOutputParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallOutputParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallOutputParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallOutputParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseClockCallParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseClockCallParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseClockCallParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCodeInterpreterToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCodeInterpreterToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCompactionItemParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItemParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactionItemParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItemParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionClick {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionClick { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionClickButtonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionClickButtonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionClickTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionClickTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionDoubleClick {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionDoubleClick { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionDoubleClickTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionDoubleClickTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionDrag {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionDrag { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionDragTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionDragTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionKeypress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionKeypress { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionKeypressTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionKeypressTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionMove {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionMove { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionMoveTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionMoveTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionScreenshot {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionScreenshot { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionScreenshotTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionScreenshotTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionScroll {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionScroll { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionScrollTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionScrollTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionType {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionType { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionTypeTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionTypeTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionWait {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionWait { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallActionWaitTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallActionWaitTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputScreenshotParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputScreenshotParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputScreenshotParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputScreenshotParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallOutputScreenshotTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallOutputScreenshotTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallParamPendingSafetyCheck {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallParamPendingSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseComputerToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseComputerToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamParamReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamParamReasoning { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseConfigurationUpdateItemParamParamReasoningExperimental
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseConfigurationUpdateItemParamParamReasoningExperimental { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamParamText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamParamText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamReasoning { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseConfigurationUpdateItemParamReasoningEffortValueLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseConfigurationUpdateItemParamReasoningEffortValueLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseConfigurationUpdateItemParamReasoningExperimental { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistent
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenResponsesResponseConfigurationUpdateItemParamReasoningExperimentalPersistentDeadlineLiteral { .. }")} }
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemParamToolsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemParamToolsUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseConfigurationUpdateItemReasoningEffortValueLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistent
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistent { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemReasoningExperimentalPersistentDeadlineLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemToolsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemToolsUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConfigurationUpdateItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConfigurationUpdateItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContainerReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContainerReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContainerReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContainerReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartAddedEventPartReasoningText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartAddedEventPartReasoningText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartAddedEventPartReasoningTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContentPartAddedEventPartReasoningTextTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartAddedEventPartUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartAddedEventPartUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartAddedEventTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseContentPartBufferAudioFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferAudioFormatUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseContentPartBufferReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartBufferReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartBufferReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartDoneEventPartReasoningText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartDoneEventPartReasoningText { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartDoneEventPartReasoningTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartDoneEventPartReasoningTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartDoneEventPartUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartDoneEventPartUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContentPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContentPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamApplyPatchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamApplyPatchCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamApplyPatchCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamApplyPatchCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamApplyPatchCallOutputStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamApplyPatchCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamApplyPatchCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamApplyPatchCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamApplyPatchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamApplyPatchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamApplyPatchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamApplyPatchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamCompactionTrigger {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamCompactionTrigger { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamCompactionTriggerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamCompactionTriggerTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamComputerCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamComputerCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamComputerCallOutputAcknowledgedSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamComputerCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamComputerCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamComputerCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamComputerCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamCustomToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamCustomToolCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamCustomToolCallOutputStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamCustomToolCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamCustomToolCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamFunctionCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamFunctionCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamFunctionCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamImageGenerationCallActionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamImageGenerationCallBackgroundLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamImageGenerationCallBackgroundLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetails
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenResponsesResponseContextInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")} }
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamImageGenerationCallOutputFormatLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamImageGenerationCallQualityLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamImageGenerationCallQualityLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamImageGenerationCallStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamImageGenerationCallTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamItemReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamItemReference { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamItemReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamItemReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamLocalShellCallActionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextInputItemParamLocalShellCallOutputStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamLocalShellCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamLocalShellCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamMcpApprovalRequestTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamMcpApprovalResponseTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMessage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamShellCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamShellCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamToolSearchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamToolSearchCall { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamToolSearchCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextInputItemParamToolSearchCallExecutionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamToolSearchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamToolSearchCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextInputItemParamToolSearchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextInputItemParamToolSearchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextToolParamCodeInterpreterAllowedCallersItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationInputFidelityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextToolParamImageGenerationInputFidelityLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationInputImageMask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationInputImageMask { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextToolParamImageGenerationOutputFormatLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationSvg { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationSvgReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationSvgReasoning { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseContextToolParamImageGenerationSvgReasoningEffortLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextToolParamImageGenerationSvgReasoningEffortLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamLocalShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamLocalShell { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamLocalShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamLocalShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamMcp { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamMcpAllowedCallersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamMcpAllowedCallersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamMcpConnectorIdLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamMcpConnectorIdLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamMcpRequireApprovalArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamMcpRequireApprovalArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseContextToolParamProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseContextToolParamProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseContextToolParamProgrammaticToolCallingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseConversation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConversation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConversationParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConversationParam { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCurrentTimeReminderParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCurrentTimeReminderParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCurrentTimeReminderParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCurrentTimeReminderParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCustomToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCustomToolCallItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallItemCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputItem { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputItemCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputItemCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputParamOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputParamOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCustomToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCustomToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseErrorMisalignmentSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseErrorMisalignmentSteer { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCallParamResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCallParamResult { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFileSearchToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFileSearchToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFormatTextJSONSchemaConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFormatTextJSONSchemaConfig { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFormatTextJSONSchemaConfigTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFormatTextJSONSchemaConfigTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFunctionShellCallOutputContentOutcomeExit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellCallOutputContentOutcomeExit { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseFunctionShellCallOutputContentOutcomeExitTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeout {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeout { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseFunctionShellCallOutputContentOutcomeTimeoutTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellCallOutputContentOutcomeUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellCallOutputContentOutcomeUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellCallOutputContentParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellCallOutputContentParam { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallCallerDirectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallCallerProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallEnvironmentValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallEnvironmentValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputCallerDirect {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutputCallerDirect { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputCallerDirectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseFunctionShellToolCallOutputCallerDirectTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputCallerProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutputCallerProgram { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputCallerProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseFunctionShellToolCallOutputCallerProgramTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionShellToolCallOutputCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionShellToolCallOutputCallerValueUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallCallerValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallCallerValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearchParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearchParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseInputImageContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageContent { .. }")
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
impl std::fmt::Debug for GenResponsesResponseOutputMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessageParamPhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageParamPhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessageParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseOutputMessageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseOutputMessageParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsCacheHit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsCacheHit { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsCacheHitTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsCacheHitTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsCacheMiss {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsCacheMiss { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsCacheMissReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsCacheMissReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsCacheMissTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsCacheMissTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFoundTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFoundTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsUnavailable {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsUnavailable { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsUnavailableTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsUnavailableTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsUnion { .. }")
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
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineParamParamReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineParamParamReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningDeadlineParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningDeadlineParamParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemParamContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemParamContent { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemParamContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemParamContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemParamSummary {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemParamSummary { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemParamSummaryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemParamSummaryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseReasoningItemParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseReasoningItemParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseServiceTierValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseServiceTierValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseStatusLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParam { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParamParamExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParamParamExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParamParamStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParamParamStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolSearchOutputItemParamParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolSearchOutputItemParamParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseToolUsageImageGenCachedTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolUsageImageGenCachedTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolUsageImageGenInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolUsageImageGenInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolUsageImageGenOutputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolUsageImageGenOutputTokensDetails { .. }")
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
impl std::fmt::Debug for GenResponsesResponseUsageInputTokensDetailsCacheWriteTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseUsageInputTokensDetailsCacheWriteTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseUsageOutputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseUsageOutputTokensDetails { .. }")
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
impl std::fmt::Debug for GenResponsesToolSearchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolSearchToolParamExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchToolParamExecutionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolSearchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolSearchToolParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolParamSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolParamSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolParamSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolParamSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolParamUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolParamUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchPreviewToolParamUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchPreviewToolParamUserLocationTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesWebSearchToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolParamFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParamFilters { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolParamImageSettings {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParamImageSettings { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolParamSearchContentTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParamSearchContentTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolParamSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParamSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolParamUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParamUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesWebSearchToolParamUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesWebSearchToolParamUserLocationTypeLiteral { .. }")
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
impl std::fmt::Debug for GenSharedComparisonFilter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedComparisonFilter { .. }")
    }
}
impl std::fmt::Debug for GenSharedComparisonFilterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedComparisonFilterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedCompoundFilter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedCompoundFilter { .. }")
    }
}
impl std::fmt::Debug for GenSharedCompoundFilterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedCompoundFilterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedCustomToolInputFormatGrammar {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedCustomToolInputFormatGrammar { .. }")
    }
}
impl std::fmt::Debug for GenSharedCustomToolInputFormatGrammarSyntaxLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedCustomToolInputFormatGrammarSyntaxLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedCustomToolInputFormatGrammarTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedCustomToolInputFormatGrammarTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedCustomToolInputFormatText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedCustomToolInputFormatText { .. }")
    }
}
impl std::fmt::Debug for GenSharedCustomToolInputFormatTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedCustomToolInputFormatTextTypeLiteral { .. }")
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
impl std::fmt::Debug for GenSharedReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoningExperimentalPersistent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningExperimentalPersistent { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoningExperimentalPersistentDeadlineLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoningExperimentalPersistentDeadlineLiteral { .. }")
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
impl std::fmt::Debug for GenSharedResponseFormatJSONObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatJSONObject { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatJSONObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatJSONObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatText { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesComputerActionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesComputerActionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesImageDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesImageDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesMcpToolCallErrorUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesMcpToolCallErrorUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesReplayToolUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesReplayToolUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseContextInputItemParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseContextInputItemParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseContextToolParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseContextToolParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseFormatTextConfigUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseFormatTextConfigUnion { .. }")
    }
}
impl std::fmt::Debug for PublicResponsesResponseFunctionCallOutputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicResponsesResponseFunctionCallOutputItemUnion { .. }")
    }
}
