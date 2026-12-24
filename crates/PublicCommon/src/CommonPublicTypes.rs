// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use crate::{Omittable, RequiredNullable};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionDiarizedSegmentTypeLiteral {
    #[serde(rename = "transcript.text.segment")]
    TranscriptTextSegment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionDiarizedTaskLiteral {
    #[serde(rename = "transcribe")]
    Transcribe,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionTextDeltaEventTypeLiteral {
    #[serde(rename = "transcript.text.delta")]
    TranscriptTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionTextDoneEventTypeLiteral {
    #[serde(rename = "transcript.text.done")]
    TranscriptTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionTextDoneEventUsageTypeLiteral {
    #[serde(rename = "tokens")]
    Tokens,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionTextSegmentEventTypeLiteral {
    #[serde(rename = "transcript.text.segment")]
    TranscriptTextSegment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionUsageDurationTypeLiteral {
    #[serde(rename = "duration")]
    Duration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionUsageTokensTypeLiteral {
    #[serde(rename = "tokens")]
    Tokens,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioTranscriptionVerboseUsageTypeLiteral {
    #[serde(rename = "duration")]
    Duration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioVoiceConsentDeletedObjectLiteral {
    #[serde(rename = "audio.voice_consent")]
    AudioVoiceConsent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioVoiceConsentObjectLiteral {
    #[serde(rename = "audio.voice_consent")]
    AudioVoiceConsent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioVoiceDeletedObjectLiteral {
    #[serde(rename = "audio.voice.deleted")]
    AudioVoiceDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioVoiceObjectLiteral {
    #[serde(rename = "audio.voice")]
    AudioVoice,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAudioVoiceTypeLiteral {
    #[serde(rename = "audio_sample")]
    AudioSample,
    #[serde(rename = "prompt")]
    Prompt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAutoFileChunkingStrategyParamTypeLiteral {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBatchObjectLiteral {
    #[serde(rename = "batch")]
    Batch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBatchStatusLiteral {
    #[serde(rename = "validating")]
    Validating,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "finalizing")]
    Finalizing,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "cancelling")]
    Cancelling,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionAllowedToolChoiceParamTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionAllowedToolsParamModeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionAssistantMessageParamRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionAudioParamFormatLiteral {
    #[serde(rename = "wav")]
    Wav,
    #[serde(rename = "aac")]
    Aac,
    #[serde(rename = "mp3")]
    Mp3,
    #[serde(rename = "flac")]
    Flac,
    #[serde(rename = "opus")]
    Opus,
    #[serde(rename = "pcm16")]
    Pcm16,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionAudioParamVoiceArm1Literal {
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
pub enum GenChatChatCompletionChoiceFinishReasonLiteral {
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "length")]
    Length,
    #[serde(rename = "tool_calls")]
    ToolCalls,
    #[serde(rename = "content_filter")]
    ContentFilter,
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionChunkChoiceDeltaRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "tool")]
    Tool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionChunkChoiceFinishReasonLiteral {
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "length")]
    Length,
    #[serde(rename = "tool_calls")]
    ToolCalls,
    #[serde(rename = "content_filter")]
    ContentFilter,
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionChunkObjectLiteral {
    #[serde(rename = "chat.completion.chunk")]
    ChatCompletionChunk,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionChunkServiceTierLiteral {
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
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImageImageURLDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "original")]
    Original,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImageParamImageURLDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "original")]
    Original,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImageParamPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImageParamPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImageParamTypeLiteral {
    #[serde(rename = "image_url")]
    ImageUrl,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImagePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImagePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartImageTypeLiteral {
    #[serde(rename = "image_url")]
    ImageUrl,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartInputAudioParamInputAudioFormatLiteral {
    #[serde(rename = "wav")]
    Wav,
    #[serde(rename = "mp3")]
    Mp3,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartInputAudioParamTypeLiteral {
    #[serde(rename = "input_audio")]
    InputAudio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartParamFilePromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartParamFilePromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartParamFileTypeLiteral {
    #[serde(rename = "file")]
    File,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartRefusalParamTypeLiteral {
    #[serde(rename = "refusal")]
    Refusal,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartTextParamPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartTextParamPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartTextParamTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartTextPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartTextPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionContentPartTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionCustomToolParamTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionDeletedObjectLiteral {
    #[serde(rename = "chat.completion.deleted")]
    ChatCompletionDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionDeveloperMessageParamRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionFunctionMessageParamRoleLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionFunctionToolParamTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionMessageAnnotationTypeLiteral {
    #[serde(rename = "url_citation")]
    UrlCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionMessageCustomToolCallTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionMessageFunctionToolCallTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionNamedToolChoiceCustomParamTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionNamedToolChoiceParamTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionObjectLiteral {
    #[serde(rename = "chat.completion")]
    ChatCompletion,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionPredictionContentParamTypeLiteral {
    #[serde(rename = "content")]
    Content,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionServiceTierLiteral {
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
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionStoreMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionSystemMessageParamRoleLiteral {
    #[serde(rename = "system")]
    System,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionToolMessageParamRoleLiteral {
    #[serde(rename = "tool")]
    Tool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionUserMessageParamRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsComputerScreenshotContentDetailLiteral {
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
pub enum GenConversationsComputerScreenshotContentPromptCacheBreakpointModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsComputerScreenshotContentPromptCacheBreakpointTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsComputerScreenshotContentTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamAdditionalToolsRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamApplyPatchCallOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamApplyPatchCallOutputTypeLiteral {
    #[serde(rename = "apply_patch_call_output")]
    ApplyPatchCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamApplyPatchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamApplyPatchCallTypeLiteral {
    #[serde(rename = "apply_patch_call")]
    ApplyPatchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamCompactionTriggerTypeLiteral {
    #[serde(rename = "compaction_trigger")]
    CompactionTrigger,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamComputerCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamComputerCallOutputTypeLiteral {
    #[serde(rename = "computer_call_output")]
    ComputerCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamFunctionCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamFunctionCallOutputTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamImageGenerationCallOutputFormatLiteral {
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
pub enum GenConversationsConversationInputItemParamImageGenerationCallQualityLiteral {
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
pub enum GenConversationsConversationInputItemParamImageGenerationCallStatusLiteral {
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
pub enum GenConversationsConversationInputItemParamImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamItemReferenceTypeLiteral {
    #[serde(rename = "item_reference")]
    ItemReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamMcpCallStatusLiteral {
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
pub enum GenConversationsConversationInputItemParamMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamShellCallOutputTypeLiteral {
    #[serde(rename = "shell_call_output")]
    ShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamShellCallTypeLiteral {
    #[serde(rename = "shell_call")]
    ShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamToolSearchCallExecutionLiteral {
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamToolSearchCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationInputItemParamToolSearchCallTypeLiteral {
    #[serde(rename = "tool_search_call")]
    ToolSearchCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemAdditionalToolsRoleLiteral {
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
pub enum GenConversationsConversationItemAdditionalToolsTypeLiteral {
    #[serde(rename = "additional_tools")]
    AdditionalTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemImageGenerationCallActionLiteral {
    #[serde(rename = "generate")]
    Generate,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemImageGenerationCallBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemImageGenerationCallErrorModerationDetailsModerationStageLiteral
{
    #[serde(rename = "input")]
    Input,
    #[serde(rename = "output")]
    Output,
    #[serde(rename = "unknown")]
    Unknown,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemImageGenerationCallOutputFormatLiteral {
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
pub enum GenConversationsConversationItemImageGenerationCallQualityLiteral {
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
pub enum GenConversationsConversationItemImageGenerationCallStatusLiteral {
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
pub enum GenConversationsConversationItemImageGenerationCallTypeLiteral {
    #[serde(rename = "image_generation_call")]
    ImageGenerationCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemLocalShellCallActionTypeLiteral {
    #[serde(rename = "exec")]
    Exec,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemLocalShellCallOutputStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemLocalShellCallOutputTypeLiteral {
    #[serde(rename = "local_shell_call_output")]
    LocalShellCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemLocalShellCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemLocalShellCallTypeLiteral {
    #[serde(rename = "local_shell_call")]
    LocalShellCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemMcpApprovalRequestTypeLiteral {
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemMcpApprovalResponseTypeLiteral {
    #[serde(rename = "mcp_approval_response")]
    McpApprovalResponse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemMcpCallStatusLiteral {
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
pub enum GenConversationsConversationItemMcpCallTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemMcpListToolsTypeLiteral {
    #[serde(rename = "mcp_list_tools")]
    McpListTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemProgramOutputStatusLiteral {
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemProgramOutputTypeLiteral {
    #[serde(rename = "program_output")]
    ProgramOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemProgramTypeLiteral {
    #[serde(rename = "program")]
    Program,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsMessageRoleLiteral {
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
pub enum GenConversationsMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsSummaryTextContentTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsTextContentTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenCreateEmbeddingResponseObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenDecisionInputImageParamDetailLiteral {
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
pub enum GenDecisionInputImageParamTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenDecisionInputMessageParamRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenDecisionInputMessageParamTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenDecisionInputTextParamTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenDecisionPromptCacheBreakpointParamModeLiteral {
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEmbeddingObjectLiteral {
    #[serde(rename = "embedding")]
    Embedding,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalCustomDataSourceConfigTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalStoredCompletionsDataSourceConfigTypeLiteral {
    #[serde(rename = "stored_completions")]
    StoredCompletions,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFileDeletedObjectLiteral {
    #[serde(rename = "file")]
    File,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFileObjectObjectLiteral {
    #[serde(rename = "file")]
    File,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFileObjectPurposeLiteral {
    #[serde(rename = "assistants")]
    Assistants,
    #[serde(rename = "assistants_output")]
    AssistantsOutput,
    #[serde(rename = "batch")]
    Batch,
    #[serde(rename = "batch_output")]
    BatchOutput,
    #[serde(rename = "fine-tune")]
    FineTune,
    #[serde(rename = "fine-tune-results")]
    FineTuneResults,
    #[serde(rename = "vision")]
    Vision,
    #[serde(rename = "user_data")]
    UserData,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFileObjectStatusLiteral {
    #[serde(rename = "uploaded")]
    Uploaded,
    #[serde(rename = "processed")]
    Processed,
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageEditCompletedEventBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageEditCompletedEventOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageEditCompletedEventQualityLiteral {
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
pub enum GenImageEditCompletedEventTypeLiteral {
    #[serde(rename = "image_edit.completed")]
    ImageEditCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageEditPartialImageEventBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageEditPartialImageEventOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageEditPartialImageEventQualityLiteral {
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
pub enum GenImageEditPartialImageEventTypeLiteral {
    #[serde(rename = "image_edit.partial_image")]
    ImageEditPartialImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageGenCompletedEventBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageGenCompletedEventOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageGenCompletedEventQualityLiteral {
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
pub enum GenImageGenCompletedEventTypeLiteral {
    #[serde(rename = "image_generation.completed")]
    ImageGenerationCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageGenPartialImageEventBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageGenPartialImageEventOutputFormatLiteral {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageGenPartialImageEventQualityLiteral {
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
pub enum GenImageGenPartialImageEventTypeLiteral {
    #[serde(rename = "image_generation.partial_image")]
    ImageGenerationPartialImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImagesResponseBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImagesResponseOutputFormatLiteral {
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
pub enum GenImagesResponseQualityLiteral {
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
pub enum GenModelObjectLiteral {
    #[serde(rename = "model")]
    Model,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesHarassmentItemLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesHarassmentThreateningItemLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesHateItemLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesHateThreateningItemLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesIllicitItemLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesIllicitViolentItemLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesSelfHarmInstructionsItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesSelfHarmIntentItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesSelfHarmItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesSexualItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesSexualMinorsItemLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesViolenceGraphicItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationCategoryAppliedInputTypesViolenceItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationImageURLInputParamTypeLiteral {
    #[serde(rename = "image_url")]
    ImageUrl,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenModerationTextInputParamTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenOtherFileChunkingStrategyObjectTypeLiteral {
    #[serde(rename = "other")]
    Other,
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
pub enum GenResponsesResponseCompactionItemParamParamTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCompactionItemTypeLiteral {
    #[serde(rename = "compaction")]
    Compaction,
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
pub enum GenResponsesResponseConfigurationUpdateItemTypeLiteral {
    #[serde(rename = "configuration_update")]
    ConfigurationUpdate,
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
pub enum GenResponsesResponseInputImageDetailLiteral {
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
pub enum GenResponsesResponseReasoningItemContentTypeLiteral {
    #[serde(rename = "reasoning_text")]
    ReasoningText,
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
pub enum GenSharedDecisionInputJSONTypeLiteral {
    #[serde(rename = "input_json")]
    InputJson,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedDecisionQuestionInputImageDetailLiteral {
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
pub enum GenSharedDecisionQuestionInputImageTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedDecisionQuestionInputTextTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsDecisionInputJSONTypeLiteral {
    #[serde(rename = "input_json")]
    InputJson,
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
pub enum GenSharedResponseFormatJSONSchemaTypeLiteral {
    #[serde(rename = "json_schema")]
    JsonSchema,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedResponseFormatTextGrammarTypeLiteral {
    #[serde(rename = "grammar")]
    Grammar,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedResponseFormatTextPythonTypeLiteral {
    #[serde(rename = "python")]
    Python,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedResponseFormatTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillObjectLiteral {
    #[serde(rename = "skill")]
    Skill,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillsSkillVersionListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillsSkillVersionObjectLiteral {
    #[serde(rename = "skill.version")]
    SkillVersion,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenStaticFileChunkingStrategyObjectParamTypeLiteral {
    #[serde(rename = "static")]
    Static,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenStaticFileChunkingStrategyObjectTypeLiteral {
    #[serde(rename = "static")]
    Static,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenUploadObjectLiteral {
    #[serde(rename = "upload")]
    Upload,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenUploadStatusLiteral {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "expired")]
    Expired,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenUploadsUploadPartObjectLiteral {
    #[serde(rename = "upload.part")]
    UploadPart,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoreDeletedObjectLiteral {
    #[serde(rename = "vector_store.deleted")]
    VectorStoreDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoreExpiresAfterAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoreObjectLiteral {
    #[serde(rename = "vector_store")]
    VectorStore,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoreSearchResponseContentTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoreStatusLiteral {
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicAudioSpeechModelLiteral {
    #[serde(rename = "tts-1")]
    Tts1,
    #[serde(rename = "tts-1-hd")]
    Tts1Hd,
    #[serde(rename = "gpt-4o-mini-tts")]
    Gpt4oMiniTts,
    #[serde(rename = "gpt-4o-mini-tts-2025-12-15")]
    Gpt4oMiniTts20251215,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicAudioTranscriptionIncludeLiteral {
    #[serde(rename = "logprobs")]
    Logprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicChatChatCompletionModalityLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicChatChatCompletionReasoningEffortValueLiteral {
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
pub enum PublicChatChatCompletionRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "tool")]
    Tool,
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicChatChatCompletionToolChoiceOptionParamArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyAllModelsArm1Literal {
    #[serde(rename = "gpt-6-astra")]
    Gpt6Astra,
    #[serde(rename = "gpt-6.2-astra")]
    Gpt62Astra,
    #[serde(rename = "gpt-6.3-astra")]
    Gpt63Astra,
    #[serde(rename = "gpt-6.1-sol")]
    Gpt61Sol,
    #[serde(rename = "gpt-6.2-sol")]
    Gpt62Sol,
    #[serde(rename = "gpt-6.1-terra")]
    Gpt61Terra,
    #[serde(rename = "gpt-6-sol")]
    Gpt6Sol,
    #[serde(rename = "gpt-6-luna")]
    Gpt6Luna,
    #[serde(rename = "gpt-5.6-sol")]
    Gpt56Sol,
    #[serde(rename = "gpt-5.6-terra")]
    Gpt56Terra,
    #[serde(rename = "gpt-5.6-luna")]
    Gpt56Luna,
    #[serde(rename = "gpt-5.5")]
    Gpt55,
    #[serde(rename = "gpt-5.5-2026-04-23")]
    Gpt5520260423,
    #[serde(rename = "gpt-5.4")]
    Gpt54,
    #[serde(rename = "gpt-5.4-mini")]
    Gpt54Mini,
    #[serde(rename = "gpt-5.4-nano")]
    Gpt54Nano,
    #[serde(rename = "gpt-5.4-mini-2026-03-17")]
    Gpt54Mini20260317,
    #[serde(rename = "gpt-5.4-nano-2026-03-17")]
    Gpt54Nano20260317,
    #[serde(rename = "gpt-5.3-chat-latest")]
    Gpt53ChatLatest,
    #[serde(rename = "gpt-5.2")]
    Gpt52,
    #[serde(rename = "gpt-5.2-2025-12-11")]
    Gpt5220251211,
    #[serde(rename = "gpt-5.2-chat-latest")]
    Gpt52ChatLatest,
    #[serde(rename = "gpt-5.2-pro")]
    Gpt52Pro,
    #[serde(rename = "gpt-5.2-pro-2025-12-11")]
    Gpt52Pro20251211,
    #[serde(rename = "gpt-5.1")]
    Gpt51,
    #[serde(rename = "gpt-5.1-2025-11-13")]
    Gpt5120251113,
    #[serde(rename = "gpt-5.1-codex")]
    Gpt51Codex,
    #[serde(rename = "gpt-5.1-mini")]
    Gpt51Mini,
    #[serde(rename = "gpt-5.1-chat-latest")]
    Gpt51ChatLatest,
    #[serde(rename = "gpt-5")]
    Gpt5,
    #[serde(rename = "gpt-5-mini")]
    Gpt5Mini,
    #[serde(rename = "gpt-5-nano")]
    Gpt5Nano,
    #[serde(rename = "gpt-5-2025-08-07")]
    Gpt520250807,
    #[serde(rename = "gpt-5-mini-2025-08-07")]
    Gpt5Mini20250807,
    #[serde(rename = "gpt-5-nano-2025-08-07")]
    Gpt5Nano20250807,
    #[serde(rename = "gpt-5-chat-latest")]
    Gpt5ChatLatest,
    #[serde(rename = "gpt-4.1")]
    Gpt41,
    #[serde(rename = "gpt-4.1-mini")]
    Gpt41Mini,
    #[serde(rename = "gpt-4.1-nano")]
    Gpt41Nano,
    #[serde(rename = "gpt-4.1-2025-04-14")]
    Gpt4120250414,
    #[serde(rename = "gpt-4.1-mini-2025-04-14")]
    Gpt41Mini20250414,
    #[serde(rename = "gpt-4.1-nano-2025-04-14")]
    Gpt41Nano20250414,
    #[serde(rename = "o4-mini")]
    O4Mini,
    #[serde(rename = "o4-mini-2025-04-16")]
    O4Mini20250416,
    #[serde(rename = "o3")]
    O3,
    #[serde(rename = "o3-2025-04-16")]
    O320250416,
    #[serde(rename = "o3-mini")]
    O3Mini,
    #[serde(rename = "o3-mini-2025-01-31")]
    O3Mini20250131,
    #[serde(rename = "o1")]
    O1,
    #[serde(rename = "o1-2024-12-17")]
    O120241217,
    #[serde(rename = "o1-preview")]
    O1Preview,
    #[serde(rename = "o1-preview-2024-09-12")]
    O1Preview20240912,
    #[serde(rename = "o1-mini")]
    O1Mini,
    #[serde(rename = "o1-mini-2024-09-12")]
    O1Mini20240912,
    #[serde(rename = "gpt-4o")]
    Gpt4o,
    #[serde(rename = "gpt-4o-2024-11-20")]
    Gpt4o20241120,
    #[serde(rename = "gpt-4o-2024-08-06")]
    Gpt4o20240806,
    #[serde(rename = "gpt-4o-2024-05-13")]
    Gpt4o20240513,
    #[serde(rename = "gpt-audio-mini")]
    GptAudioMini,
    #[serde(rename = "gpt-audio-mini-2025-12-15")]
    GptAudioMini20251215,
    #[serde(rename = "gpt-4o-audio-preview")]
    Gpt4oAudioPreview,
    #[serde(rename = "gpt-4o-audio-preview-2024-10-01")]
    Gpt4oAudioPreview20241001,
    #[serde(rename = "gpt-4o-audio-preview-2024-12-17")]
    Gpt4oAudioPreview20241217,
    #[serde(rename = "gpt-4o-audio-preview-2025-06-03")]
    Gpt4oAudioPreview20250603,
    #[serde(rename = "gpt-4o-mini-audio-preview")]
    Gpt4oMiniAudioPreview,
    #[serde(rename = "gpt-4o-mini-audio-preview-2024-12-17")]
    Gpt4oMiniAudioPreview20241217,
    #[serde(rename = "gpt-4o-search-preview")]
    Gpt4oSearchPreview,
    #[serde(rename = "gpt-4o-mini-search-preview")]
    Gpt4oMiniSearchPreview,
    #[serde(rename = "gpt-4o-search-preview-2025-03-11")]
    Gpt4oSearchPreview20250311,
    #[serde(rename = "gpt-4o-mini-search-preview-2025-03-11")]
    Gpt4oMiniSearchPreview20250311,
    #[serde(rename = "chatgpt-4o-latest")]
    Chatgpt4oLatest,
    #[serde(rename = "codex-mini-latest")]
    CodexMiniLatest,
    #[serde(rename = "gpt-4o-mini")]
    Gpt4oMini,
    #[serde(rename = "gpt-4o-mini-2024-07-18")]
    Gpt4oMini20240718,
    #[serde(rename = "gpt-4-turbo")]
    Gpt4Turbo,
    #[serde(rename = "gpt-4-turbo-2024-04-09")]
    Gpt4Turbo20240409,
    #[serde(rename = "gpt-4-0125-preview")]
    Gpt40125Preview,
    #[serde(rename = "gpt-4-turbo-preview")]
    Gpt4TurboPreview,
    #[serde(rename = "gpt-4-1106-preview")]
    Gpt41106Preview,
    #[serde(rename = "gpt-4-vision-preview")]
    Gpt4VisionPreview,
    #[serde(rename = "gpt-4")]
    Gpt4,
    #[serde(rename = "gpt-4-0314")]
    Gpt40314,
    #[serde(rename = "gpt-4-0613")]
    Gpt40613,
    #[serde(rename = "gpt-4-32k")]
    Gpt432k,
    #[serde(rename = "gpt-4-32k-0314")]
    Gpt432k0314,
    #[serde(rename = "gpt-4-32k-0613")]
    Gpt432k0613,
    #[serde(rename = "gpt-3.5-turbo")]
    Gpt35Turbo,
    #[serde(rename = "gpt-3.5-turbo-16k")]
    Gpt35Turbo16k,
    #[serde(rename = "gpt-3.5-turbo-0301")]
    Gpt35Turbo0301,
    #[serde(rename = "gpt-3.5-turbo-0613")]
    Gpt35Turbo0613,
    #[serde(rename = "gpt-3.5-turbo-1106")]
    Gpt35Turbo1106,
    #[serde(rename = "gpt-3.5-turbo-0125")]
    Gpt35Turbo0125,
    #[serde(rename = "gpt-3.5-turbo-16k-0613")]
    Gpt35Turbo16k0613,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyAllModelsArm2Literal {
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
pub enum PublicEmptyAudioModelLiteral {
    #[serde(rename = "whisper-1")]
    Whisper1,
    #[serde(rename = "gpt-transcribe")]
    GptTranscribe,
    #[serde(rename = "gpt-4o-transcribe")]
    Gpt4oTranscribe,
    #[serde(rename = "gpt-4o-mini-transcribe")]
    Gpt4oMiniTranscribe,
    #[serde(rename = "gpt-4o-mini-transcribe-2025-12-15")]
    Gpt4oMiniTranscribe20251215,
    #[serde(rename = "gpt-4o-transcribe-diarize")]
    Gpt4oTranscribeDiarize,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyAudioResponseFormatLiteral {
    #[serde(rename = "json")]
    Json,
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "srt")]
    Srt,
    #[serde(rename = "verbose_json")]
    VerboseJson,
    #[serde(rename = "vtt")]
    Vtt,
    #[serde(rename = "diarized_json")]
    DiarizedJson,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyChatModelLiteral {
    #[serde(rename = "gpt-6-astra")]
    Gpt6Astra,
    #[serde(rename = "gpt-6.2-astra")]
    Gpt62Astra,
    #[serde(rename = "gpt-6.3-astra")]
    Gpt63Astra,
    #[serde(rename = "gpt-6.1-sol")]
    Gpt61Sol,
    #[serde(rename = "gpt-6.2-sol")]
    Gpt62Sol,
    #[serde(rename = "gpt-6.1-terra")]
    Gpt61Terra,
    #[serde(rename = "gpt-6-sol")]
    Gpt6Sol,
    #[serde(rename = "gpt-6-luna")]
    Gpt6Luna,
    #[serde(rename = "gpt-5.6-sol")]
    Gpt56Sol,
    #[serde(rename = "gpt-5.6-terra")]
    Gpt56Terra,
    #[serde(rename = "gpt-5.6-luna")]
    Gpt56Luna,
    #[serde(rename = "gpt-5.5")]
    Gpt55,
    #[serde(rename = "gpt-5.5-2026-04-23")]
    Gpt5520260423,
    #[serde(rename = "gpt-5.4")]
    Gpt54,
    #[serde(rename = "gpt-5.4-mini")]
    Gpt54Mini,
    #[serde(rename = "gpt-5.4-nano")]
    Gpt54Nano,
    #[serde(rename = "gpt-5.4-mini-2026-03-17")]
    Gpt54Mini20260317,
    #[serde(rename = "gpt-5.4-nano-2026-03-17")]
    Gpt54Nano20260317,
    #[serde(rename = "gpt-5.3-chat-latest")]
    Gpt53ChatLatest,
    #[serde(rename = "gpt-5.2")]
    Gpt52,
    #[serde(rename = "gpt-5.2-2025-12-11")]
    Gpt5220251211,
    #[serde(rename = "gpt-5.2-chat-latest")]
    Gpt52ChatLatest,
    #[serde(rename = "gpt-5.2-pro")]
    Gpt52Pro,
    #[serde(rename = "gpt-5.2-pro-2025-12-11")]
    Gpt52Pro20251211,
    #[serde(rename = "gpt-5.1")]
    Gpt51,
    #[serde(rename = "gpt-5.1-2025-11-13")]
    Gpt5120251113,
    #[serde(rename = "gpt-5.1-codex")]
    Gpt51Codex,
    #[serde(rename = "gpt-5.1-mini")]
    Gpt51Mini,
    #[serde(rename = "gpt-5.1-chat-latest")]
    Gpt51ChatLatest,
    #[serde(rename = "gpt-5")]
    Gpt5,
    #[serde(rename = "gpt-5-mini")]
    Gpt5Mini,
    #[serde(rename = "gpt-5-nano")]
    Gpt5Nano,
    #[serde(rename = "gpt-5-2025-08-07")]
    Gpt520250807,
    #[serde(rename = "gpt-5-mini-2025-08-07")]
    Gpt5Mini20250807,
    #[serde(rename = "gpt-5-nano-2025-08-07")]
    Gpt5Nano20250807,
    #[serde(rename = "gpt-5-chat-latest")]
    Gpt5ChatLatest,
    #[serde(rename = "gpt-4.1")]
    Gpt41,
    #[serde(rename = "gpt-4.1-mini")]
    Gpt41Mini,
    #[serde(rename = "gpt-4.1-nano")]
    Gpt41Nano,
    #[serde(rename = "gpt-4.1-2025-04-14")]
    Gpt4120250414,
    #[serde(rename = "gpt-4.1-mini-2025-04-14")]
    Gpt41Mini20250414,
    #[serde(rename = "gpt-4.1-nano-2025-04-14")]
    Gpt41Nano20250414,
    #[serde(rename = "o4-mini")]
    O4Mini,
    #[serde(rename = "o4-mini-2025-04-16")]
    O4Mini20250416,
    #[serde(rename = "o3")]
    O3,
    #[serde(rename = "o3-2025-04-16")]
    O320250416,
    #[serde(rename = "o3-mini")]
    O3Mini,
    #[serde(rename = "o3-mini-2025-01-31")]
    O3Mini20250131,
    #[serde(rename = "o1")]
    O1,
    #[serde(rename = "o1-2024-12-17")]
    O120241217,
    #[serde(rename = "o1-preview")]
    O1Preview,
    #[serde(rename = "o1-preview-2024-09-12")]
    O1Preview20240912,
    #[serde(rename = "o1-mini")]
    O1Mini,
    #[serde(rename = "o1-mini-2024-09-12")]
    O1Mini20240912,
    #[serde(rename = "gpt-4o")]
    Gpt4o,
    #[serde(rename = "gpt-4o-2024-11-20")]
    Gpt4o20241120,
    #[serde(rename = "gpt-4o-2024-08-06")]
    Gpt4o20240806,
    #[serde(rename = "gpt-4o-2024-05-13")]
    Gpt4o20240513,
    #[serde(rename = "gpt-audio-mini")]
    GptAudioMini,
    #[serde(rename = "gpt-audio-mini-2025-12-15")]
    GptAudioMini20251215,
    #[serde(rename = "gpt-4o-audio-preview")]
    Gpt4oAudioPreview,
    #[serde(rename = "gpt-4o-audio-preview-2024-10-01")]
    Gpt4oAudioPreview20241001,
    #[serde(rename = "gpt-4o-audio-preview-2024-12-17")]
    Gpt4oAudioPreview20241217,
    #[serde(rename = "gpt-4o-audio-preview-2025-06-03")]
    Gpt4oAudioPreview20250603,
    #[serde(rename = "gpt-4o-mini-audio-preview")]
    Gpt4oMiniAudioPreview,
    #[serde(rename = "gpt-4o-mini-audio-preview-2024-12-17")]
    Gpt4oMiniAudioPreview20241217,
    #[serde(rename = "gpt-4o-search-preview")]
    Gpt4oSearchPreview,
    #[serde(rename = "gpt-4o-mini-search-preview")]
    Gpt4oMiniSearchPreview,
    #[serde(rename = "gpt-4o-search-preview-2025-03-11")]
    Gpt4oSearchPreview20250311,
    #[serde(rename = "gpt-4o-mini-search-preview-2025-03-11")]
    Gpt4oMiniSearchPreview20250311,
    #[serde(rename = "chatgpt-4o-latest")]
    Chatgpt4oLatest,
    #[serde(rename = "codex-mini-latest")]
    CodexMiniLatest,
    #[serde(rename = "gpt-4o-mini")]
    Gpt4oMini,
    #[serde(rename = "gpt-4o-mini-2024-07-18")]
    Gpt4oMini20240718,
    #[serde(rename = "gpt-4-turbo")]
    Gpt4Turbo,
    #[serde(rename = "gpt-4-turbo-2024-04-09")]
    Gpt4Turbo20240409,
    #[serde(rename = "gpt-4-0125-preview")]
    Gpt40125Preview,
    #[serde(rename = "gpt-4-turbo-preview")]
    Gpt4TurboPreview,
    #[serde(rename = "gpt-4-1106-preview")]
    Gpt41106Preview,
    #[serde(rename = "gpt-4-vision-preview")]
    Gpt4VisionPreview,
    #[serde(rename = "gpt-4")]
    Gpt4,
    #[serde(rename = "gpt-4-0314")]
    Gpt40314,
    #[serde(rename = "gpt-4-0613")]
    Gpt40613,
    #[serde(rename = "gpt-4-32k")]
    Gpt432k,
    #[serde(rename = "gpt-4-32k-0314")]
    Gpt432k0314,
    #[serde(rename = "gpt-4-32k-0613")]
    Gpt432k0613,
    #[serde(rename = "gpt-3.5-turbo")]
    Gpt35Turbo,
    #[serde(rename = "gpt-3.5-turbo-16k")]
    Gpt35Turbo16k,
    #[serde(rename = "gpt-3.5-turbo-0301")]
    Gpt35Turbo0301,
    #[serde(rename = "gpt-3.5-turbo-0613")]
    Gpt35Turbo0613,
    #[serde(rename = "gpt-3.5-turbo-1106")]
    Gpt35Turbo1106,
    #[serde(rename = "gpt-3.5-turbo-0125")]
    Gpt35Turbo0125,
    #[serde(rename = "gpt-3.5-turbo-16k-0613")]
    Gpt35Turbo16k0613,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyEmbeddingModelLiteral {
    #[serde(rename = "text-embedding-ada-002")]
    TextEmbeddingAda002,
    #[serde(rename = "text-embedding-3-small")]
    TextEmbedding3Small,
    #[serde(rename = "text-embedding-3-large")]
    TextEmbedding3Large,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyFilePurposeLiteral {
    #[serde(rename = "assistants")]
    Assistants,
    #[serde(rename = "batch")]
    Batch,
    #[serde(rename = "fine-tune")]
    FineTune,
    #[serde(rename = "vision")]
    Vision,
    #[serde(rename = "user_data")]
    UserData,
    #[serde(rename = "evals")]
    Evals,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyImageModelLiteral {
    #[serde(rename = "gpt-image-1.5")]
    GptImage15,
    #[serde(rename = "gpt-image-2")]
    GptImage2,
    #[serde(rename = "gpt-image-2-2026-04-21")]
    GptImage220260421,
    #[serde(rename = "gpt-image-2.5-sunburst")]
    GptImage25Sunburst,
    #[serde(rename = "gpt-image-2.5-sunburst-2026-09-08")]
    GptImage25Sunburst20260908,
    #[serde(rename = "gpt-image-2.5-flare")]
    GptImage25Flare,
    #[serde(rename = "gpt-image-2.5-flare-2026-09-08")]
    GptImage25Flare20260908,
    #[serde(rename = "gpt-image-2.6-sunburst")]
    GptImage26Sunburst,
    #[serde(rename = "gpt-image-2.6-flare")]
    GptImage26Flare,
    #[serde(rename = "gpt-image-1")]
    GptImage1,
    #[serde(rename = "gpt-image-1-mini")]
    GptImage1Mini,
    #[serde(rename = "chatgpt-image-latest")]
    ChatgptImageLatest,
    #[serde(rename = "dall-e-2")]
    DallE2,
    #[serde(rename = "dall-e-3")]
    DallE3,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyModerationModelLiteral {
    #[serde(rename = "omni-moderation-latest")]
    OmniModerationLatest,
    #[serde(rename = "omni-moderation-2024-09-26")]
    OmniModeration20240926,
    #[serde(rename = "text-moderation-latest")]
    TextModerationLatest,
    #[serde(rename = "text-moderation-stable")]
    TextModerationStable,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyReasoningEffortValueLiteral {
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
pub enum PublicEmptyResponsesModelArm1Literal {
    #[serde(rename = "gpt-6-astra")]
    Gpt6Astra,
    #[serde(rename = "gpt-6.2-astra")]
    Gpt62Astra,
    #[serde(rename = "gpt-6.3-astra")]
    Gpt63Astra,
    #[serde(rename = "gpt-6.1-sol")]
    Gpt61Sol,
    #[serde(rename = "gpt-6.2-sol")]
    Gpt62Sol,
    #[serde(rename = "gpt-6.1-terra")]
    Gpt61Terra,
    #[serde(rename = "gpt-6-sol")]
    Gpt6Sol,
    #[serde(rename = "gpt-6-luna")]
    Gpt6Luna,
    #[serde(rename = "gpt-5.6-sol")]
    Gpt56Sol,
    #[serde(rename = "gpt-5.6-terra")]
    Gpt56Terra,
    #[serde(rename = "gpt-5.6-luna")]
    Gpt56Luna,
    #[serde(rename = "gpt-5.5")]
    Gpt55,
    #[serde(rename = "gpt-5.5-2026-04-23")]
    Gpt5520260423,
    #[serde(rename = "gpt-5.4")]
    Gpt54,
    #[serde(rename = "gpt-5.4-mini")]
    Gpt54Mini,
    #[serde(rename = "gpt-5.4-nano")]
    Gpt54Nano,
    #[serde(rename = "gpt-5.4-mini-2026-03-17")]
    Gpt54Mini20260317,
    #[serde(rename = "gpt-5.4-nano-2026-03-17")]
    Gpt54Nano20260317,
    #[serde(rename = "gpt-5.3-chat-latest")]
    Gpt53ChatLatest,
    #[serde(rename = "gpt-5.2")]
    Gpt52,
    #[serde(rename = "gpt-5.2-2025-12-11")]
    Gpt5220251211,
    #[serde(rename = "gpt-5.2-chat-latest")]
    Gpt52ChatLatest,
    #[serde(rename = "gpt-5.2-pro")]
    Gpt52Pro,
    #[serde(rename = "gpt-5.2-pro-2025-12-11")]
    Gpt52Pro20251211,
    #[serde(rename = "gpt-5.1")]
    Gpt51,
    #[serde(rename = "gpt-5.1-2025-11-13")]
    Gpt5120251113,
    #[serde(rename = "gpt-5.1-codex")]
    Gpt51Codex,
    #[serde(rename = "gpt-5.1-mini")]
    Gpt51Mini,
    #[serde(rename = "gpt-5.1-chat-latest")]
    Gpt51ChatLatest,
    #[serde(rename = "gpt-5")]
    Gpt5,
    #[serde(rename = "gpt-5-mini")]
    Gpt5Mini,
    #[serde(rename = "gpt-5-nano")]
    Gpt5Nano,
    #[serde(rename = "gpt-5-2025-08-07")]
    Gpt520250807,
    #[serde(rename = "gpt-5-mini-2025-08-07")]
    Gpt5Mini20250807,
    #[serde(rename = "gpt-5-nano-2025-08-07")]
    Gpt5Nano20250807,
    #[serde(rename = "gpt-5-chat-latest")]
    Gpt5ChatLatest,
    #[serde(rename = "gpt-4.1")]
    Gpt41,
    #[serde(rename = "gpt-4.1-mini")]
    Gpt41Mini,
    #[serde(rename = "gpt-4.1-nano")]
    Gpt41Nano,
    #[serde(rename = "gpt-4.1-2025-04-14")]
    Gpt4120250414,
    #[serde(rename = "gpt-4.1-mini-2025-04-14")]
    Gpt41Mini20250414,
    #[serde(rename = "gpt-4.1-nano-2025-04-14")]
    Gpt41Nano20250414,
    #[serde(rename = "o4-mini")]
    O4Mini,
    #[serde(rename = "o4-mini-2025-04-16")]
    O4Mini20250416,
    #[serde(rename = "o3")]
    O3,
    #[serde(rename = "o3-2025-04-16")]
    O320250416,
    #[serde(rename = "o3-mini")]
    O3Mini,
    #[serde(rename = "o3-mini-2025-01-31")]
    O3Mini20250131,
    #[serde(rename = "o1")]
    O1,
    #[serde(rename = "o1-2024-12-17")]
    O120241217,
    #[serde(rename = "o1-preview")]
    O1Preview,
    #[serde(rename = "o1-preview-2024-09-12")]
    O1Preview20240912,
    #[serde(rename = "o1-mini")]
    O1Mini,
    #[serde(rename = "o1-mini-2024-09-12")]
    O1Mini20240912,
    #[serde(rename = "gpt-4o")]
    Gpt4o,
    #[serde(rename = "gpt-4o-2024-11-20")]
    Gpt4o20241120,
    #[serde(rename = "gpt-4o-2024-08-06")]
    Gpt4o20240806,
    #[serde(rename = "gpt-4o-2024-05-13")]
    Gpt4o20240513,
    #[serde(rename = "gpt-audio-mini")]
    GptAudioMini,
    #[serde(rename = "gpt-audio-mini-2025-12-15")]
    GptAudioMini20251215,
    #[serde(rename = "gpt-4o-audio-preview")]
    Gpt4oAudioPreview,
    #[serde(rename = "gpt-4o-audio-preview-2024-10-01")]
    Gpt4oAudioPreview20241001,
    #[serde(rename = "gpt-4o-audio-preview-2024-12-17")]
    Gpt4oAudioPreview20241217,
    #[serde(rename = "gpt-4o-audio-preview-2025-06-03")]
    Gpt4oAudioPreview20250603,
    #[serde(rename = "gpt-4o-mini-audio-preview")]
    Gpt4oMiniAudioPreview,
    #[serde(rename = "gpt-4o-mini-audio-preview-2024-12-17")]
    Gpt4oMiniAudioPreview20241217,
    #[serde(rename = "gpt-4o-search-preview")]
    Gpt4oSearchPreview,
    #[serde(rename = "gpt-4o-mini-search-preview")]
    Gpt4oMiniSearchPreview,
    #[serde(rename = "gpt-4o-search-preview-2025-03-11")]
    Gpt4oSearchPreview20250311,
    #[serde(rename = "gpt-4o-mini-search-preview-2025-03-11")]
    Gpt4oMiniSearchPreview20250311,
    #[serde(rename = "chatgpt-4o-latest")]
    Chatgpt4oLatest,
    #[serde(rename = "codex-mini-latest")]
    CodexMiniLatest,
    #[serde(rename = "gpt-4o-mini")]
    Gpt4oMini,
    #[serde(rename = "gpt-4o-mini-2024-07-18")]
    Gpt4oMini20240718,
    #[serde(rename = "gpt-4-turbo")]
    Gpt4Turbo,
    #[serde(rename = "gpt-4-turbo-2024-04-09")]
    Gpt4Turbo20240409,
    #[serde(rename = "gpt-4-0125-preview")]
    Gpt40125Preview,
    #[serde(rename = "gpt-4-turbo-preview")]
    Gpt4TurboPreview,
    #[serde(rename = "gpt-4-1106-preview")]
    Gpt41106Preview,
    #[serde(rename = "gpt-4-vision-preview")]
    Gpt4VisionPreview,
    #[serde(rename = "gpt-4")]
    Gpt4,
    #[serde(rename = "gpt-4-0314")]
    Gpt40314,
    #[serde(rename = "gpt-4-0613")]
    Gpt40613,
    #[serde(rename = "gpt-4-32k")]
    Gpt432k,
    #[serde(rename = "gpt-4-32k-0314")]
    Gpt432k0314,
    #[serde(rename = "gpt-4-32k-0613")]
    Gpt432k0613,
    #[serde(rename = "gpt-3.5-turbo")]
    Gpt35Turbo,
    #[serde(rename = "gpt-3.5-turbo-16k")]
    Gpt35Turbo16k,
    #[serde(rename = "gpt-3.5-turbo-0301")]
    Gpt35Turbo0301,
    #[serde(rename = "gpt-3.5-turbo-0613")]
    Gpt35Turbo0613,
    #[serde(rename = "gpt-3.5-turbo-1106")]
    Gpt35Turbo1106,
    #[serde(rename = "gpt-3.5-turbo-0125")]
    Gpt35Turbo0125,
    #[serde(rename = "gpt-3.5-turbo-16k-0613")]
    Gpt35Turbo16k0613,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicEmptyResponsesModelArm2Literal {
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
pub enum GenAudioTranscriptionUsageUnion {
    Alternative1(Box<GenAudioTranscriptionUsageTokens>),
    Alternative2(Box<GenAudioTranscriptionUsageDuration>),
}

impl<'de> Deserialize<'de> for GenAudioTranscriptionUsageUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscriptionUsageTokens>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscriptionUsageDuration>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenChatChatCompletionAssistantMessageParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenChatChatCompletionAssistantMessageParamContentUnion {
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
pub enum GenChatChatCompletionAudioParamVoiceUnion {
    Alternative1(String),
    Alternative2(GenChatChatCompletionAudioParamVoiceArm1Literal),
    Alternative3(Box<GenChatChatCompletionAudioParamVoiceID>),
}

impl<'de> Deserialize<'de> for GenChatChatCompletionAudioParamVoiceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<GenChatChatCompletionAudioParamVoiceArm1Literal>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionAudioParamVoiceID>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenChatChatCompletionDeveloperMessageParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Box<GenChatChatCompletionContentPartTextParam>>),
}

impl<'de> Deserialize<'de> for GenChatChatCompletionDeveloperMessageParamContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Vec<Box<GenChatChatCompletionContentPartTextParam>>>(&value)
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
pub enum GenChatChatCompletionPredictionContentParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Box<GenChatChatCompletionContentPartTextParam>>),
}

impl<'de> Deserialize<'de> for GenChatChatCompletionPredictionContentParamContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Vec<Box<GenChatChatCompletionContentPartTextParam>>>(&value)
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
pub enum GenChatChatCompletionSystemMessageParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenChatChatCompletionSystemMessageParamContentUnion {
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
pub enum GenChatChatCompletionToolMessageParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenChatChatCompletionToolMessageParamContentUnion {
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
pub enum GenChatChatCompletionUserMessageParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenChatChatCompletionUserMessageParamContentUnion {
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
pub enum GenDecisionInputMessageParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenDecisionInputMessageParamContentUnion {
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
pub enum GenSharedComparisonFilterValueArm4ItemUnion {
    Alternative1(String),
    Alternative2(i64),
    Alternative3(f64),
}

impl<'de> Deserialize<'de> for GenSharedComparisonFilterValueArm4ItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<f64>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenSharedComparisonFilterValueUnion {
    Alternative1(String),
    Alternative2(i64),
    Alternative3(f64),
    Alternative4(bool),
    Alternative5(Vec<GenSharedComparisonFilterValueArm4ItemUnion>),
}

impl<'de> Deserialize<'de> for GenSharedComparisonFilterValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<f64>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<bool>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Vec<GenSharedComparisonFilterValueArm4ItemUnion>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenSharedDecisionInputJSONDataUnion {
    Alternative1(Vec<BTreeMap<String, Option<Value>>>),
    Alternative2(BTreeMap<String, Option<Value>>),
}

impl<'de> Deserialize<'de> for GenSharedDecisionInputJSONDataUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Vec<BTreeMap<String, Option<Value>>>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<BTreeMap<String, Option<Value>>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenSharedParamsDecisionInputJSONDataUnion {
    Alternative1(BTreeMap<String, Option<Value>>),
    Alternative2(Vec<BTreeMap<String, Option<Value>>>),
}

impl<'de> Deserialize<'de> for GenSharedParamsDecisionInputJSONDataUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<BTreeMap<String, Option<Value>>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<BTreeMap<String, Option<Value>>>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenVectorStoreSearchResponseAttributesEntryUnion {
    Alternative1(String),
    Alternative2(f64),
    Alternative3(bool),
}

impl<'de> Deserialize<'de> for GenVectorStoreSearchResponseAttributesEntryUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<f64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<bool>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicAudioTranscriptionCreateResponseUnion {
    Alternative1(Box<GenAudioTranscription>),
    Alternative2(Box<GenAudioTranscriptionDiarized>),
    Alternative3(Box<GenAudioTranscriptionVerbose>),
}

impl<'de> Deserialize<'de> for PublicAudioTranscriptionCreateResponseUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscription>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscriptionDiarized>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscriptionVerbose>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicAudioTranscriptionStreamEventUnion {
    Alternative1(Box<GenAudioTranscriptionTextSegmentEvent>),
    Alternative2(Box<GenAudioTranscriptionTextDeltaEvent>),
    Alternative3(Box<GenAudioTranscriptionTextDoneEvent>),
}

impl<'de> Deserialize<'de> for PublicAudioTranscriptionStreamEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscriptionTextSegmentEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscriptionTextDeltaEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenAudioTranscriptionTextDoneEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicAudioTranslationCreateResponseUnion {
    Alternative1(Box<GenAudioTranslation>),
    Alternative2(Box<GenAudioTranslationVerbose>),
}

impl<'de> Deserialize<'de> for PublicAudioTranslationCreateResponseUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenAudioTranslation>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenAudioTranslationVerbose>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicChatChatCompletionContentPartParamUnion {
    Alternative1(Box<GenChatChatCompletionContentPartTextParam>),
    Alternative2(Box<GenChatChatCompletionContentPartImageParam>),
    Alternative3(Box<GenChatChatCompletionContentPartInputAudioParam>),
    Alternative4(Box<GenChatChatCompletionContentPartParamFile>),
}

impl<'de> Deserialize<'de> for PublicChatChatCompletionContentPartParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionContentPartTextParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionContentPartImageParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenChatChatCompletionContentPartInputAudioParam>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionContentPartParamFile>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicChatChatCompletionMessageParamUnion {
    Alternative1(Box<GenChatChatCompletionDeveloperMessageParam>),
    Alternative2(Box<GenChatChatCompletionSystemMessageParam>),
    Alternative3(Box<GenChatChatCompletionUserMessageParam>),
    Alternative4(Box<GenChatChatCompletionAssistantMessageParam>),
    Alternative5(Box<GenChatChatCompletionToolMessageParam>),
    Alternative6(Box<GenChatChatCompletionFunctionMessageParam>),
}

impl<'de> Deserialize<'de> for PublicChatChatCompletionMessageParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionDeveloperMessageParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionSystemMessageParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionUserMessageParam>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionAssistantMessageParam>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionToolMessageParam>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionFunctionMessageParam>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicChatChatCompletionMessageToolCallUnionUnion {
    Alternative1(Box<GenChatChatCompletionMessageFunctionToolCall>),
    Alternative2(Box<GenChatChatCompletionMessageCustomToolCall>),
}

impl<'de> Deserialize<'de> for PublicChatChatCompletionMessageToolCallUnionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionMessageFunctionToolCall>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionMessageCustomToolCall>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicChatChatCompletionToolChoiceOptionParamUnion {
    Alternative1(PublicChatChatCompletionToolChoiceOptionParamArm0Literal),
    Alternative2(Box<GenChatChatCompletionAllowedToolChoiceParam>),
    Alternative3(Box<GenChatChatCompletionNamedToolChoiceParam>),
    Alternative4(Box<GenChatChatCompletionNamedToolChoiceCustomParam>),
}

impl<'de> Deserialize<'de> for PublicChatChatCompletionToolChoiceOptionParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<PublicChatChatCompletionToolChoiceOptionParamArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionAllowedToolChoiceParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionNamedToolChoiceParam>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenChatChatCompletionNamedToolChoiceCustomParam>>(&value)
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
pub enum PublicChatChatCompletionToolUnionParamUnion {
    Alternative1(Box<GenChatChatCompletionFunctionToolParam>),
    Alternative2(Box<GenChatChatCompletionCustomToolParam>),
}

impl<'de> Deserialize<'de> for PublicChatChatCompletionToolUnionParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionFunctionToolParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenChatChatCompletionCustomToolParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicConversationsConversationInputItemParamUnion {
    Alternative1(Box<GenResponsesEasyInputMessageParam>),
    Alternative2(Box<GenConversationsConversationInputItemParamMessage>),
    Alternative3(Box<GenResponsesResponseOutputMessageParam>),
    Alternative4(Box<GenResponsesResponseFileSearchToolCallParam>),
    Alternative5(Box<GenResponsesResponseComputerToolCallParam>),
    Alternative6(Box<GenConversationsConversationInputItemParamComputerCallOutput>),
    Alternative7(Box<GenResponsesResponseFunctionWebSearchParam>),
    Alternative8(Box<GenResponsesResponseFunctionToolCallParam>),
    Alternative9(Box<GenConversationsConversationInputItemParamFunctionCallOutput>),
    Alternative10(Box<GenConversationsConversationInputItemParamToolSearchCall>),
    Alternative11(Box<GenResponsesResponseToolSearchOutputItemParamParam>),
    Alternative12(Box<GenConversationsConversationInputItemParamAdditionalTools>),
    Alternative13(Box<GenResponsesResponseReasoningItemParam>),
    Alternative14(Box<GenResponsesResponseCompactionItemParamParam>),
    Alternative15(Box<GenConversationsConversationInputItemParamImageGenerationCall>),
    Alternative16(Box<GenResponsesResponseCodeInterpreterToolCallParam>),
    Alternative17(Box<GenConversationsConversationInputItemParamLocalShellCall>),
    Alternative18(Box<GenConversationsConversationInputItemParamLocalShellCallOutput>),
    Alternative19(Box<GenConversationsConversationInputItemParamShellCall>),
    Alternative20(Box<GenConversationsConversationInputItemParamShellCallOutput>),
    Alternative21(Box<GenConversationsConversationInputItemParamApplyPatchCall>),
    Alternative22(Box<GenConversationsConversationInputItemParamApplyPatchCallOutput>),
    Alternative23(Box<GenConversationsConversationInputItemParamMcpListTools>),
    Alternative24(Box<GenConversationsConversationInputItemParamMcpApprovalRequest>),
    Alternative25(Box<GenConversationsConversationInputItemParamMcpApprovalResponse>),
    Alternative26(Box<GenConversationsConversationInputItemParamMcpCall>),
    Alternative27(Box<GenResponsesResponseCustomToolCallOutputParam>),
    Alternative28(Box<GenResponsesResponseCustomToolCallParam>),
    Alternative29(Box<GenConversationsConversationInputItemParamCompactionTrigger>),
    Alternative30(Box<GenConversationsConversationInputItemParamItemReference>),
    Alternative31(Box<GenConversationsConversationInputItemParamProgram>),
    Alternative32(Box<GenConversationsConversationInputItemParamProgramOutput>),
}

impl<'de> Deserialize<'de> for PublicConversationsConversationInputItemParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenResponsesEasyInputMessageParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamMessage>>(&value)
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
            Box<GenConversationsConversationInputItemParamComputerCallOutput>,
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
            Box<GenConversationsConversationInputItemParamFunctionCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamToolSearchCall>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseToolSearchOutputItemParamParam>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamAdditionalTools>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningItemParam>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompactionItemParamParam>>(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenConversationsConversationInputItemParamImageGenerationCall>,
        >(&value)
        {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseCodeInterpreterToolCallParam>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamLocalShellCall>>(&value)
        {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenConversationsConversationInputItemParamLocalShellCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamShellCall>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamApplyPatchCall>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenConversationsConversationInputItemParamApplyPatchCallOutput>,
        >(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamMcpListTools>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenConversationsConversationInputItemParamMcpApprovalRequest>,
        >(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenConversationsConversationInputItemParamMcpApprovalResponse>,
        >(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamMcpCall>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutputParam>>(&value)
        {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallParam>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenConversationsConversationInputItemParamCompactionTrigger>,
        >(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamItemReference>>(&value)
        {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamProgram>>(&value)
        {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationInputItemParamProgramOutput>>(&value)
        {
            return Ok(Self::Alternative32(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicConversationsConversationItemUnion {
    Alternative1(Box<GenConversationsMessage>),
    Alternative2(Box<GenResponsesResponseFunctionToolCallItem>),
    Alternative3(Box<GenResponsesResponseFunctionToolCallOutputItem>),
    Alternative4(Box<GenResponsesResponseFileSearchToolCall>),
    Alternative5(Box<GenResponsesResponseFunctionWebSearch>),
    Alternative6(Box<GenConversationsConversationItemImageGenerationCall>),
    Alternative7(Box<GenResponsesResponseComputerToolCall>),
    Alternative8(Box<GenResponsesResponseComputerToolCallOutputItem>),
    Alternative9(Box<GenResponsesResponseToolSearchCall>),
    Alternative10(Box<GenResponsesResponseToolSearchOutputItem>),
    Alternative11(Box<GenConversationsConversationItemAdditionalTools>),
    Alternative12(Box<GenResponsesResponseConfigurationUpdateItem>),
    Alternative13(Box<GenResponsesResponseReasoningItem>),
    Alternative14(Box<GenConversationsConversationItemProgram>),
    Alternative15(Box<GenConversationsConversationItemProgramOutput>),
    Alternative16(Box<GenResponsesResponseCompactionItem>),
    Alternative17(Box<GenResponsesResponseCodeInterpreterToolCall>),
    Alternative18(Box<GenConversationsConversationItemLocalShellCall>),
    Alternative19(Box<GenConversationsConversationItemLocalShellCallOutput>),
    Alternative20(Box<GenResponsesResponseFunctionShellToolCall>),
    Alternative21(Box<GenResponsesResponseFunctionShellToolCallOutput>),
    Alternative22(Box<GenResponsesResponseApplyPatchToolCall>),
    Alternative23(Box<GenResponsesResponseApplyPatchToolCallOutput>),
    Alternative24(Box<GenConversationsConversationItemMcpListTools>),
    Alternative25(Box<GenConversationsConversationItemMcpApprovalRequest>),
    Alternative26(Box<GenConversationsConversationItemMcpApprovalResponse>),
    Alternative27(Box<GenConversationsConversationItemMcpCall>),
    Alternative28(Box<GenResponsesResponseCustomToolCall>),
    Alternative29(Box<GenResponsesResponseCustomToolCallOutput>),
}

impl<'de> Deserialize<'de> for PublicConversationsConversationItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenConversationsMessage>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionToolCallItem>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionWebSearch>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationItemImageGenerationCall>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseComputerToolCall>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseComputerToolCallOutputItem>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolSearchCall>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseToolSearchOutputItem>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationItemAdditionalTools>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseConfigurationUpdateItem>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseReasoningItem>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenConversationsConversationItemProgram>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenConversationsConversationItemProgramOutput>>(&value)
        {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCompactionItem>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationItemLocalShellCall>>(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationItemLocalShellCallOutput>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCall>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenResponsesResponseFunctionShellToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCall>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseApplyPatchToolCallOutput>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenConversationsConversationItemMcpListTools>>(&value)
        {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationItemMcpApprovalRequest>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenConversationsConversationItemMcpApprovalResponse>>(&value)
        {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenConversationsConversationItemMcpCall>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCall>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenResponsesResponseCustomToolCallOutput>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyAllModelsUnion {
    Alternative1(String),
    Alternative2(PublicEmptyAllModelsArm1Literal),
    Alternative3(PublicEmptyAllModelsArm2Literal),
}

impl<'de> Deserialize<'de> for PublicEmptyAllModelsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<PublicEmptyAllModelsArm1Literal>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<PublicEmptyAllModelsArm2Literal>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyCustomToolInputFormatUnion {
    Alternative1(Box<GenSharedCustomToolInputFormatText>),
    Alternative2(Box<GenSharedCustomToolInputFormatGrammar>),
}

impl<'de> Deserialize<'de> for PublicEmptyCustomToolInputFormatUnion {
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
pub enum PublicEmptyDecisionInputPartUnionParamUnion {
    Alternative1(Box<GenDecisionInputTextParam>),
    Alternative2(Box<GenDecisionInputImageParam>),
    Alternative3(Box<GenSharedParamsDecisionInputJSON>),
}

impl<'de> Deserialize<'de> for PublicEmptyDecisionInputPartUnionParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenDecisionInputTextParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenDecisionInputImageParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedParamsDecisionInputJSON>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyDecisionQuestionInputPartUnion {
    Alternative1(Box<GenSharedDecisionQuestionInputText>),
    Alternative2(Box<GenSharedDecisionQuestionInputImage>),
    Alternative3(Box<GenSharedDecisionInputJSON>),
}

impl<'de> Deserialize<'de> for PublicEmptyDecisionQuestionInputPartUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenSharedDecisionQuestionInputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedDecisionQuestionInputImage>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedDecisionInputJSON>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyFileChunkingStrategyParamUnion {
    Alternative1(Box<GenAutoFileChunkingStrategyParam>),
    Alternative2(Box<GenStaticFileChunkingStrategyObjectParam>),
}

impl<'de> Deserialize<'de> for PublicEmptyFileChunkingStrategyParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenAutoFileChunkingStrategyParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenStaticFileChunkingStrategyObjectParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyFileChunkingStrategyUnion {
    Alternative1(Box<GenStaticFileChunkingStrategyObject>),
    Alternative2(Box<GenOtherFileChunkingStrategyObject>),
}

impl<'de> Deserialize<'de> for PublicEmptyFileChunkingStrategyUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenStaticFileChunkingStrategyObject>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenOtherFileChunkingStrategyObject>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyImageEditStreamEventUnion {
    Alternative1(Box<GenImageEditPartialImageEvent>),
    Alternative2(Box<GenImageEditCompletedEvent>),
}

impl<'de> Deserialize<'de> for PublicEmptyImageEditStreamEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenImageEditPartialImageEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenImageEditCompletedEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyImageGenStreamEventUnion {
    Alternative1(Box<GenImageGenPartialImageEvent>),
    Alternative2(Box<GenImageGenCompletedEvent>),
}

impl<'de> Deserialize<'de> for PublicEmptyImageGenStreamEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenImageGenPartialImageEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenImageGenCompletedEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyModerationMultiModalInputParamUnion {
    Alternative1(Box<GenModerationImageURLInputParam>),
    Alternative2(Box<GenModerationTextInputParam>),
}

impl<'de> Deserialize<'de> for PublicEmptyModerationMultiModalInputParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenModerationImageURLInputParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenModerationTextInputParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicEmptyResponsesModelUnion {
    Alternative1(String),
    Alternative2(PublicEmptyResponsesModelArm1Literal),
    Alternative3(PublicEmptyResponsesModelArm2Literal),
}

impl<'de> Deserialize<'de> for PublicEmptyResponsesModelUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<PublicEmptyResponsesModelArm1Literal>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<PublicEmptyResponsesModelArm2Literal>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscription {
    pub text: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub languages: Optional<Vec<Box<GenAudioTranscriptionLanguage>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Vec<Box<GenAudioTranscriptionLogprob>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<GenAudioTranscriptionUsageUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionDiarized {
    pub duration: f64,
    pub segments: Vec<Value>,
    pub task: GenAudioTranscriptionDiarizedTaskLiteral,
    pub text: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionDiarizedSegment {
    pub id: String,
    pub end: f64,
    pub speaker: String,
    pub start: f64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionDiarizedSegmentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionLanguage {
    pub code: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionLogprob {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub token: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub bytes: Optional<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprob: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionSegment {
    pub id: i64,
    #[serde(rename = "avg_logprob")]
    pub avgLogprob: f64,
    #[serde(rename = "compression_ratio")]
    pub compressionRatio: f64,
    pub end: f64,
    #[serde(rename = "no_speech_prob")]
    pub noSpeechProb: f64,
    pub seek: i64,
    pub start: f64,
    pub temperature: f64,
    pub text: String,
    pub tokens: Vec<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionTextDeltaEvent {
    pub delta: String,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionTextDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "segment_id"
    )]
    pub segmentId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionTextDoneEvent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionTextDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub languages: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenAudioTranscriptionTextDoneEventUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionTextDoneEventUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionTextDoneEventUsageTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_token_details"
    )]
    pub inputTokenDetails: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionTextSegmentEvent {
    pub id: String,
    pub end: f64,
    pub speaker: String,
    pub start: f64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionTextSegmentEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionUsageDuration {
    pub seconds: f64,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionUsageDurationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionUsageTokens {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionUsageTokensTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_token_details"
    )]
    pub inputTokenDetails: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionVerbose {
    pub duration: f64,
    pub language: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub segments: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenAudioTranscriptionVerboseUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub words: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionVerboseUsage {
    pub seconds: f64,
    #[serde(rename = "type")]
    pub wireType: GenAudioTranscriptionVerboseUsageTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranscriptionWord {
    pub end: f64,
    pub start: f64,
    pub word: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranslation {
    pub text: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioTranslationVerbose {
    pub duration: f64,
    pub language: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub segments: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoice {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenAudioVoiceObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenAudioVoiceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoiceConsent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub language: String,
    pub name: String,
    pub object: GenAudioVoiceConsentObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoiceConsentDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenAudioVoiceConsentDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoiceDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenAudioVoiceDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenAutoFileChunkingStrategyParam {
    #[serde(rename = "type")]
    pub wireType: GenAutoFileChunkingStrategyParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatch {
    pub id: String,
    #[serde(rename = "completion_window")]
    pub completionWindow: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub endpoint: String,
    #[serde(rename = "input_file_id")]
    pub inputFileId: String,
    pub object: GenBatchObjectLiteral,
    pub status: GenBatchStatusLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cancelled_at"
    )]
    pub cancelledAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cancelling_at"
    )]
    pub cancellingAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completed_at"
    )]
    pub completedAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "error_file_id"
    )]
    pub errorFileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub errors: Optional<Box<GenBatchErrors>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expired_at"
    )]
    pub expiredAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "failed_at"
    )]
    pub failedAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "finalizing_at"
    )]
    pub finalizingAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "in_progress_at"
    )]
    pub inProgressAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_file_id"
    )]
    pub outputFileId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "request_counts"
    )]
    pub requestCounts: Optional<Box<GenBatchRequestCounts>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBatchUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub line: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchErrors {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Vec<Box<GenBatchError>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchRequestCounts {
    pub completed: i64,
    pub failed: i64,
    pub total: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenBatchUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "output_tokens_details")]
    pub outputTokensDetails: Box<GenBatchUsageOutputTokensDetails>,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchUsageInputTokensDetails {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchUsageOutputTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletion {
    pub id: String,
    pub choices: Vec<Box<GenChatChatCompletionChoice>>,
    pub created: i64,
    pub model: String,
    pub object: GenChatChatCompletionObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Box<GenChatChatCompletionModeration>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenChatChatCompletionServiceTierLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "system_fingerprint"
    )]
    pub systemFingerprint: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenCompletionUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionAllowedToolChoiceParam {
    #[serde(rename = "allowed_tools")]
    pub allowedTools: Box<GenChatChatCompletionAllowedToolsParam>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionAllowedToolChoiceParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionAllowedToolsParam {
    pub mode: GenChatChatCompletionAllowedToolsParamModeLiteral,
    pub tools: Vec<BTreeMap<String, Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionAssistantMessageParam {
    pub role: GenChatChatCompletionAssistantMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenChatChatCompletionAssistantMessageParamAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<GenChatChatCompletionAssistantMessageParamContentUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "function_call"
    )]
    pub functionCall: Optional<Box<GenChatChatCompletionAssistantMessageParamFunctionCall>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub name: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refusal: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "tool_calls"
    )]
    pub toolCalls: Omittable<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionAssistantMessageParamAudio {
    pub id: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionAssistantMessageParamFunctionCall {
    pub arguments: String,
    pub name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionAudio {
    pub id: String,
    pub data: String,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub transcript: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionAudioParam {
    pub format: GenChatChatCompletionAudioParamFormatLiteral,
    pub voice: GenChatChatCompletionAudioParamVoiceUnion,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionAudioParamVoiceID {
    pub id: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionChoice {
    #[serde(rename = "finish_reason")]
    pub finishReason: GenChatChatCompletionChoiceFinishReasonLiteral,
    pub index: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Box<GenChatChatCompletionChoiceLogprobs>>,
    pub message: Box<GenChatChatCompletionMessage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionChoiceLogprobs {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refusal: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionChunk {
    pub id: String,
    pub choices: Vec<Box<GenChatChatCompletionChunkChoice>>,
    pub created: i64,
    pub model: String,
    pub object: GenChatChatCompletionChunkObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Box<GenChatChatCompletionChunkModeration>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenChatChatCompletionChunkServiceTierLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "system_fingerprint"
    )]
    pub systemFingerprint: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenCompletionUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionChunkChoice {
    pub delta: Box<GenChatChatCompletionChunkChoiceDelta>,
    pub index: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "finish_reason"
    )]
    pub finishReason: Optional<GenChatChatCompletionChunkChoiceFinishReasonLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Box<GenChatChatCompletionChunkChoiceLogprobs>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionChunkChoiceDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "function_call"
    )]
    pub functionCall: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refusal: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<GenChatChatCompletionChunkChoiceDeltaRoleLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_calls"
    )]
    pub toolCalls: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionChunkChoiceLogprobs {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refusal: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionChunkModeration {
    pub input: Value,
    pub output: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionContentPartImage {
    #[serde(rename = "image_url")]
    pub imageUrl: Box<GenChatChatCompletionContentPartImageImageURL>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionContentPartImageTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenChatChatCompletionContentPartImagePromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionContentPartImageImageURL {
    pub url: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenChatChatCompletionContentPartImageImageURLDetailLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartImageParam {
    #[serde(rename = "image_url")]
    pub imageUrl: Box<GenChatChatCompletionContentPartImageParamImageURL>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionContentPartImageParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Omittable<Box<GenChatChatCompletionContentPartImageParamPromptCacheBreakpoint>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartImageParamImageURL {
    pub url: String,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub detail: Omittable<GenChatChatCompletionContentPartImageParamImageURLDetailLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartImageParamPromptCacheBreakpoint {
    pub mode: GenChatChatCompletionContentPartImageParamPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ttl: Omittable<GenChatChatCompletionContentPartImageParamPromptCacheBreakpointTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionContentPartImagePromptCacheBreakpoint {
    pub mode: GenChatChatCompletionContentPartImagePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenChatChatCompletionContentPartImagePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartInputAudioParam {
    #[serde(rename = "input_audio")]
    pub inputAudio: Box<GenChatChatCompletionContentPartInputAudioParamInputAudio>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionContentPartInputAudioParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Omittable<Box<GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpoint>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartInputAudioParamInputAudio {
    pub data: String,
    pub format: GenChatChatCompletionContentPartInputAudioParamInputAudioFormatLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpoint {
    pub mode: GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ttl:
        Omittable<GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartParamFile {
    pub file: Box<GenChatChatCompletionContentPartParamFileFile>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionContentPartParamFileTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Omittable<Box<GenChatChatCompletionContentPartParamFilePromptCacheBreakpoint>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartParamFileFile {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "file_data"
    )]
    pub fileData: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub filename: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartParamFilePromptCacheBreakpoint {
    pub mode: GenChatChatCompletionContentPartParamFilePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ttl: Omittable<GenChatChatCompletionContentPartParamFilePromptCacheBreakpointTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartRefusalParam {
    pub refusal: String,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionContentPartRefusalParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionContentPartText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionContentPartTextTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenChatChatCompletionContentPartTextPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartTextParam {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionContentPartTextParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Omittable<Box<GenChatChatCompletionContentPartTextParamPromptCacheBreakpoint>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionContentPartTextParamPromptCacheBreakpoint {
    pub mode: GenChatChatCompletionContentPartTextParamPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub ttl: Omittable<GenChatChatCompletionContentPartTextParamPromptCacheBreakpointTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionContentPartTextPromptCacheBreakpoint {
    pub mode: GenChatChatCompletionContentPartTextPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenChatChatCompletionContentPartTextPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionCustomToolParam {
    pub custom: Box<GenChatChatCompletionCustomToolParamCustom>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionCustomToolParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionCustomToolParamCustom {
    pub name: String,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub description: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub format: Omittable<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenChatChatCompletionDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionDeveloperMessageParam {
    pub content: GenChatChatCompletionDeveloperMessageParamContentUnion,
    pub role: GenChatChatCompletionDeveloperMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub name: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionFunctionCallOptionParam {
    pub name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionFunctionMessageParam {
    pub content: RequiredNullable<String>,
    pub name: String,
    pub role: GenChatChatCompletionFunctionMessageParamRoleLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionFunctionTool {
    pub function: Box<GenSharedFunctionDefinition>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionFunctionToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionFunctionToolParam {
    pub function: Box<GenSharedParamsFunctionDefinition>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionFunctionToolParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessage {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refusal: Optional<String>,
    pub role: GenChatChatCompletionMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotations: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "function_call"
    )]
    pub functionCall: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_calls"
    )]
    pub toolCalls: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessageAnnotation {
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionMessageAnnotationTypeLiteral,
    #[serde(rename = "url_citation")]
    pub urlCitation: Box<GenChatChatCompletionMessageAnnotationURLCitation>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessageAnnotationURLCitation {
    #[serde(rename = "end_index")]
    pub endIndex: i64,
    #[serde(rename = "start_index")]
    pub startIndex: i64,
    pub title: String,
    pub url: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessageCustomToolCall {
    pub id: String,
    pub custom: Box<GenChatChatCompletionMessageCustomToolCallCustom>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionMessageCustomToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessageCustomToolCallCustom {
    pub input: String,
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessageFunctionCall {
    pub arguments: String,
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessageFunctionToolCall {
    pub id: String,
    pub function: Box<GenChatChatCompletionMessageFunctionToolCallFunction>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionMessageFunctionToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionMessageFunctionToolCallFunction {
    pub arguments: String,
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionModeration {
    pub input: Value,
    pub output: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionNamedToolChoiceCustomParam {
    pub custom: Box<GenChatChatCompletionNamedToolChoiceCustomParamCustom>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionNamedToolChoiceCustomParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionNamedToolChoiceCustomParamCustom {
    pub name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionNamedToolChoiceParam {
    pub function: Box<GenChatChatCompletionNamedToolChoiceParamFunction>,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionNamedToolChoiceParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionNamedToolChoiceParamFunction {
    pub name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionPredictionContentParam {
    pub content: GenChatChatCompletionPredictionContentParamContentUnion,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionPredictionContentParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionStoreMessage {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refusal: Optional<String>,
    pub role: GenChatChatCompletionStoreMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotations: Optional<Vec<Box<GenChatChatCompletionMessageAnnotation>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenChatChatCompletionAudio>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "function_call"
    )]
    pub functionCall: Optional<Box<GenChatChatCompletionMessageFunctionCall>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_calls"
    )]
    pub toolCalls: Optional<Vec<Value>>,
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "content_parts"
    )]
    pub contentParts: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionSystemMessageParam {
    pub content: GenChatChatCompletionSystemMessageParamContentUnion,
    pub role: GenChatChatCompletionSystemMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub name: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionTokenLogprob {
    pub token: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub bytes: Optional<Vec<i64>>,
    pub logprob: f64,
    #[serde(rename = "top_logprobs")]
    pub topLogprobs: Vec<Box<GenChatChatCompletionTokenLogprobTopLogprob>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionTokenLogprobTopLogprob {
    pub token: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub bytes: Optional<Vec<i64>>,
    pub logprob: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionToolMessageParam {
    pub content: GenChatChatCompletionToolMessageParamContentUnion,
    pub role: GenChatChatCompletionToolMessageParamRoleLiteral,
    #[serde(rename = "tool_call_id")]
    pub toolCallId: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenChatChatCompletionUserMessageParam {
    pub content: GenChatChatCompletionUserMessageParamContentUnion,
    pub role: GenChatChatCompletionUserMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub name: Omittable<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenCompletionUsage {
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completion_tokens_details"
    )]
    pub completionTokensDetails: Optional<Box<GenCompletionUsageCompletionTokensDetails>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_tokens_details"
    )]
    pub promptTokensDetails: Optional<Box<GenCompletionUsagePromptTokensDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenCompletionUsageCompletionTokensDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "accepted_prediction_tokens"
    )]
    pub acceptedPredictionTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_tokens"
    )]
    pub audioTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_tokens"
    )]
    pub reasoningTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "rejected_prediction_tokens"
    )]
    pub rejectedPredictionTokens: Optional<i64>,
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
pub struct GenCompletionUsagePromptTokensDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "audio_tokens"
    )]
    pub audioTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cache_write_tokens"
    )]
    pub cacheWriteTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cached_tokens"
    )]
    pub cachedTokens: Optional<i64>,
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
pub struct GenConversationsComputerScreenshotContent {
    pub detail: GenConversationsComputerScreenshotContentDetailLiteral,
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
    #[serde(rename = "type")]
    pub wireType: GenConversationsComputerScreenshotContentTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint:
        Optional<Box<GenConversationsComputerScreenshotContentPromptCacheBreakpoint>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsComputerScreenshotContentPromptCacheBreakpoint {
    pub mode: GenConversationsComputerScreenshotContentPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenConversationsComputerScreenshotContentPromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamAdditionalTools {
    pub role: GenConversationsConversationInputItemParamAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamAdditionalToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamApplyPatchCall {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub operation: Value,
    pub status: GenConversationsConversationInputItemParamApplyPatchCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamApplyPatchCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamApplyPatchCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenConversationsConversationInputItemParamApplyPatchCallOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamApplyPatchCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamCompactionTrigger {
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamCompactionTriggerTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamComputerCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Box<GenResponsesResponseComputerToolCallOutputScreenshotParam>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamComputerCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledged_safety_checks"
    )]
    pub acknowledgedSafetyChecks: Optional<
        Vec<
            Box<
                GenConversationsConversationInputItemParamComputerCallOutputAcknowledgedSafetyCheck,
            >,
        >,
    >,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenConversationsConversationInputItemParamComputerCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamComputerCallOutputAcknowledgedSafetyCheck {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub message: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamFunctionCallOutput {
    pub output: Value,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamFunctionCallOutputTypeLiteral,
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
    pub status: Optional<GenConversationsConversationInputItemParamFunctionCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamImageGenerationCall {
    pub id: String,
    pub result: RequiredNullable<String>,
    pub status: GenConversationsConversationInputItemParamImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action:
        Optional<GenConversationsConversationInputItemParamImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background:
        Optional<GenConversationsConversationInputItemParamImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub error: Omittable<Box<GenConversationsConversationInputItemParamImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat:
        Optional<GenConversationsConversationInputItemParamImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality:
        Optional<GenConversationsConversationInputItemParamImageGenerationCallQualityLiteral>,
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
        Omittable<Box<GenConversationsConversationInputItemParamImageGenerationCallSvgUsage>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamImageGenerationCallError {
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
        Box<GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetails>,
    >,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage: GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamImageGenerationCallSvgUsage {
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
pub struct GenConversationsConversationInputItemParamItemReference {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenConversationsConversationInputItemParamItemReferenceTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamLocalShellCall {
    pub id: String,
    pub action: Box<GenConversationsConversationInputItemParamLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenConversationsConversationInputItemParamLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamLocalShellCallTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamLocalShellCallActionTypeLiteral,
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
pub struct GenConversationsConversationInputItemParamLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status:
        Optional<GenConversationsConversationInputItemParamLocalShellCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamMcpApprovalRequestTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamMcpApprovalResponse {
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamMcpCallTypeLiteral,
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
    pub status: Omittable<GenConversationsConversationInputItemParamMcpCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenConversationsConversationInputItemParamMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamMcpListToolsTool {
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
pub struct GenConversationsConversationInputItemParamMessage {
    pub content: Vec<Value>,
    pub role: GenConversationsConversationInputItemParamMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub status: Omittable<GenConversationsConversationInputItemParamMessageStatusLiteral>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenConversationsConversationInputItemParamMessageTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamProgramTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenConversationsConversationInputItemParamProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamProgramOutputTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamShellCall {
    pub action: Box<GenConversationsConversationInputItemParamShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamShellCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub caller: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub environment: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenConversationsConversationInputItemParamShellCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamShellCallAction {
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
pub struct GenConversationsConversationInputItemParamShellCallOutput {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub output: Vec<Box<GenResponsesResponseFunctionShellCallOutputContentParam>>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamShellCallOutputTypeLiteral,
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
    pub status: Optional<GenConversationsConversationInputItemParamShellCallOutputStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConversationsConversationInputItemParamToolSearchCall {
    pub arguments: Value,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationInputItemParamToolSearchCallTypeLiteral,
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
        Omittable<GenConversationsConversationInputItemParamToolSearchCallExecutionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenConversationsConversationInputItemParamToolSearchCallStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemAdditionalTools {
    pub id: String,
    pub role: GenConversationsConversationItemAdditionalToolsRoleLiteral,
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemAdditionalToolsTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemImageGenerationCall {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub result: Optional<String>,
    pub status: GenConversationsConversationItemImageGenerationCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemImageGenerationCallTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<GenConversationsConversationItemImageGenerationCallActionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenConversationsConversationItemImageGenerationCallBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenConversationsConversationItemImageGenerationCallError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat:
        Optional<GenConversationsConversationItemImageGenerationCallOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenConversationsConversationItemImageGenerationCallQualityLiteral>,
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
    pub svgUsage: Optional<Box<GenConversationsConversationItemImageGenerationCallSvgUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemImageGenerationCallError {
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
        Optional<Box<GenConversationsConversationItemImageGenerationCallErrorModerationDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemImageGenerationCallErrorModerationDetails {
    pub categories: Vec<String>,
    #[serde(rename = "moderation_stage")]
    pub moderationStage: GenConversationsConversationItemImageGenerationCallErrorModerationDetailsModerationStageLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemImageGenerationCallSvgUsage {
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
pub struct GenConversationsConversationItemLocalShellCall {
    pub id: String,
    pub action: Box<GenConversationsConversationItemLocalShellCallAction>,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub status: GenConversationsConversationItemLocalShellCallStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemLocalShellCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemLocalShellCallAction {
    pub command: Vec<String>,
    pub env: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemLocalShellCallActionTypeLiteral,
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
pub struct GenConversationsConversationItemLocalShellCallOutput {
    pub id: String,
    pub output: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemLocalShellCallOutputTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenConversationsConversationItemLocalShellCallOutputStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemMcpApprovalRequest {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemMcpApprovalRequestTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemMcpApprovalResponse {
    pub id: String,
    #[serde(rename = "approval_request_id")]
    pub approvalRequestId: String,
    pub approve: bool,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemMcpApprovalResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemMcpCall {
    pub id: String,
    pub arguments: String,
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemMcpCallTypeLiteral,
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
    pub status: Optional<GenConversationsConversationItemMcpCallStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemMcpListTools {
    pub id: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub tools: Vec<Box<GenConversationsConversationItemMcpListToolsTool>>,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemMcpListToolsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemMcpListToolsTool {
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
pub struct GenConversationsConversationItemProgram {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub code: String,
    pub fingerprint: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemProgramTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemProgramOutput {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub result: String,
    pub status: GenConversationsConversationItemProgramOutputStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsConversationItemProgramOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsMessage {
    pub id: String,
    pub content: Vec<Value>,
    pub role: GenConversationsMessageRoleLiteral,
    pub status: GenConversationsMessageStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenConversationsMessageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenConversationsMessagePhaseLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsSummaryTextContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsSummaryTextContentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsTextContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenConversationsTextContentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenCreateEmbeddingResponse {
    pub data: Vec<Box<GenEmbedding>>,
    pub model: String,
    pub object: GenCreateEmbeddingResponseObjectLiteral,
    pub usage: Box<GenCreateEmbeddingResponseUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenCreateEmbeddingResponseUsage {
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenDecisionInputImageParam {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenDecisionInputImageParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenDecisionInputImageParamDetailLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenDecisionPromptCacheBreakpointParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenDecisionInputMessageParam {
    pub content: GenDecisionInputMessageParamContentUnion,
    pub role: GenDecisionInputMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenDecisionInputMessageParamTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenDecisionInputTextParam {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenDecisionInputTextParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_breakpoint"
    )]
    pub promptCacheBreakpoint: Optional<Box<GenDecisionPromptCacheBreakpointParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenDecisionPromptCacheBreakpointParam {
    pub mode: GenDecisionPromptCacheBreakpointParamModeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEmbedding {
    pub embedding: Vec<f64>,
    pub index: i64,
    pub object: GenEmbeddingObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalCustomDataSourceConfig {
    pub schema: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenEvalCustomDataSourceConfigTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalStoredCompletionsDataSourceConfig {
    pub schema: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenEvalStoredCompletionsDataSourceConfigTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFileDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenFileDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFileObject {
    pub id: String,
    pub bytes: i64,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub filename: String,
    pub object: GenFileObjectObjectLiteral,
    pub purpose: GenFileObjectPurposeLiteral,
    pub status: GenFileObjectStatusLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "status_details"
    )]
    pub statusDetails: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImage {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "b64_json"
    )]
    pub b64Json: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "encrypted_edit_state"
    )]
    pub encryptedEditState: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "revised_prompt"
    )]
    pub revisedPrompt: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageEditCompletedEvent {
    #[serde(rename = "b64_json")]
    pub b64Json: String,
    pub background: GenImageEditCompletedEventBackgroundLiteral,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "output_format")]
    pub outputFormat: GenImageEditCompletedEventOutputFormatLiteral,
    pub quality: GenImageEditCompletedEventQualityLiteral,
    pub size: String,
    #[serde(rename = "type")]
    pub wireType: GenImageEditCompletedEventTypeLiteral,
    pub usage: Box<GenImageEditCompletedEventUsage>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageEditCompletedEventUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenImageEditCompletedEventUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageEditCompletedEventUsageInputTokensDetails {
    #[serde(rename = "image_tokens")]
    pub imageTokens: i64,
    #[serde(rename = "text_tokens")]
    pub textTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageEditPartialImageEvent {
    #[serde(rename = "b64_json")]
    pub b64Json: String,
    pub background: GenImageEditPartialImageEventBackgroundLiteral,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "output_format")]
    pub outputFormat: GenImageEditPartialImageEventOutputFormatLiteral,
    #[serde(rename = "partial_image_index")]
    pub partialImageIndex: i64,
    pub quality: GenImageEditPartialImageEventQualityLiteral,
    pub size: String,
    #[serde(rename = "type")]
    pub wireType: GenImageEditPartialImageEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageGenCompletedEvent {
    #[serde(rename = "b64_json")]
    pub b64Json: String,
    pub background: GenImageGenCompletedEventBackgroundLiteral,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "output_format")]
    pub outputFormat: GenImageGenCompletedEventOutputFormatLiteral,
    pub quality: GenImageGenCompletedEventQualityLiteral,
    pub size: String,
    #[serde(rename = "type")]
    pub wireType: GenImageGenCompletedEventTypeLiteral,
    pub usage: Box<GenImageGenCompletedEventUsage>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageGenCompletedEventUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenImageGenCompletedEventUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageGenCompletedEventUsageInputTokensDetails {
    #[serde(rename = "image_tokens")]
    pub imageTokens: i64,
    #[serde(rename = "text_tokens")]
    pub textTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageGenPartialImageEvent {
    #[serde(rename = "b64_json")]
    pub b64Json: String,
    pub background: GenImageGenPartialImageEventBackgroundLiteral,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "output_format")]
    pub outputFormat: GenImageGenPartialImageEventOutputFormatLiteral,
    #[serde(rename = "partial_image_index")]
    pub partialImageIndex: i64,
    pub quality: GenImageGenPartialImageEventQualityLiteral,
    pub size: String,
    #[serde(rename = "type")]
    pub wireType: GenImageGenPartialImageEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImagesResponse {
    pub created: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenImagesResponseBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Vec<Box<GenImage>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<GenImagesResponseOutputFormatLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenImagesResponseQualityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "svg_usage"
    )]
    pub svgUsage: Optional<Box<GenImagesResponseSvgUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenImagesResponseUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImagesResponseSvgUsage {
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
pub struct GenImagesResponseUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenImagesResponseUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_tokens_details"
    )]
    pub outputTokensDetails: Optional<Box<GenImagesResponseUsageOutputTokensDetails>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImagesResponseUsageInputTokensDetails {
    #[serde(rename = "image_tokens")]
    pub imageTokens: i64,
    #[serde(rename = "text_tokens")]
    pub textTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImagesResponseUsageOutputTokensDetails {
    #[serde(rename = "image_tokens")]
    pub imageTokens: i64,
    #[serde(rename = "text_tokens")]
    pub textTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModel {
    pub id: String,
    pub created: i64,
    pub object: GenModelObjectLiteral,
    #[serde(rename = "owned_by")]
    pub ownedBy: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "shutdown_date"
    )]
    pub shutdownDate: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModelDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModeration {
    pub categories: Box<GenModerationCategories>,
    #[serde(rename = "category_applied_input_types")]
    pub categoryAppliedInputTypes: Box<GenModerationCategoryAppliedInputTypes>,
    #[serde(rename = "category_scores")]
    pub categoryScores: Box<GenModerationCategoryScores>,
    pub flagged: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModerationCategories {
    pub harassment: bool,
    #[serde(rename = "harassment/threatening")]
    pub harassmentThreatening: bool,
    pub hate: bool,
    #[serde(rename = "hate/threatening")]
    pub hateThreatening: bool,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub illicit: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "illicit/violent"
    )]
    pub illicitViolent: Optional<bool>,
    #[serde(rename = "self-harm")]
    pub selfHarm: bool,
    #[serde(rename = "self-harm/instructions")]
    pub selfHarmInstructions: bool,
    #[serde(rename = "self-harm/intent")]
    pub selfHarmIntent: bool,
    pub sexual: bool,
    #[serde(rename = "sexual/minors")]
    pub sexualMinors: bool,
    pub violence: bool,
    #[serde(rename = "violence/graphic")]
    pub violenceGraphic: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModerationCategoryAppliedInputTypes {
    pub harassment: Vec<GenModerationCategoryAppliedInputTypesHarassmentItemLiteral>,
    #[serde(rename = "harassment/threatening")]
    pub harassmentThreatening:
        Vec<GenModerationCategoryAppliedInputTypesHarassmentThreateningItemLiteral>,
    pub hate: Vec<GenModerationCategoryAppliedInputTypesHateItemLiteral>,
    #[serde(rename = "hate/threatening")]
    pub hateThreatening: Vec<GenModerationCategoryAppliedInputTypesHateThreateningItemLiteral>,
    pub illicit: Vec<GenModerationCategoryAppliedInputTypesIllicitItemLiteral>,
    #[serde(rename = "illicit/violent")]
    pub illicitViolent: Vec<GenModerationCategoryAppliedInputTypesIllicitViolentItemLiteral>,
    #[serde(rename = "self-harm")]
    pub selfHarm: Vec<GenModerationCategoryAppliedInputTypesSelfHarmItemLiteral>,
    #[serde(rename = "self-harm/instructions")]
    pub selfHarmInstructions:
        Vec<GenModerationCategoryAppliedInputTypesSelfHarmInstructionsItemLiteral>,
    #[serde(rename = "self-harm/intent")]
    pub selfHarmIntent: Vec<GenModerationCategoryAppliedInputTypesSelfHarmIntentItemLiteral>,
    pub sexual: Vec<GenModerationCategoryAppliedInputTypesSexualItemLiteral>,
    #[serde(rename = "sexual/minors")]
    pub sexualMinors: Vec<GenModerationCategoryAppliedInputTypesSexualMinorsItemLiteral>,
    pub violence: Vec<GenModerationCategoryAppliedInputTypesViolenceItemLiteral>,
    #[serde(rename = "violence/graphic")]
    pub violenceGraphic: Vec<GenModerationCategoryAppliedInputTypesViolenceGraphicItemLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModerationCategoryScores {
    pub harassment: f64,
    #[serde(rename = "harassment/threatening")]
    pub harassmentThreatening: f64,
    pub hate: f64,
    #[serde(rename = "hate/threatening")]
    pub hateThreatening: f64,
    pub illicit: f64,
    #[serde(rename = "illicit/violent")]
    pub illicitViolent: f64,
    #[serde(rename = "self-harm")]
    pub selfHarm: f64,
    #[serde(rename = "self-harm/instructions")]
    pub selfHarmInstructions: f64,
    #[serde(rename = "self-harm/intent")]
    pub selfHarmIntent: f64,
    pub sexual: f64,
    #[serde(rename = "sexual/minors")]
    pub sexualMinors: f64,
    pub violence: f64,
    #[serde(rename = "violence/graphic")]
    pub violenceGraphic: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModerationCreateResponse {
    pub id: String,
    pub model: String,
    pub results: Vec<Box<GenModeration>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenModerationImageURLInputParam {
    #[serde(rename = "image_url")]
    pub imageUrl: Box<GenModerationImageUrlInputParamImageURL>,
    #[serde(rename = "type")]
    pub wireType: GenModerationImageURLInputParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenModerationImageUrlInputParamImageURL {
    pub url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenModerationTextInputParam {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenModerationTextInputParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenOtherFileChunkingStrategyObject {
    #[serde(rename = "type")]
    pub wireType: GenOtherFileChunkingStrategyObjectTypeLiteral,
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
    pub tools: Optional<Value>,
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
    pub caller: Optional<Option<Value>>,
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
pub struct GenResponsesResponseInputFilePromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputFilePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputFilePromptCacheBreakpointTtlLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseInputImage {
    pub detail: GenResponsesResponseInputImageDetailLiteral,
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
pub struct GenResponsesResponseInputImagePromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputImagePromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputImagePromptCacheBreakpointTtlLiteral>,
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
pub struct GenResponsesResponseInputTextPromptCacheBreakpoint {
    pub mode: GenResponsesResponseInputTextPromptCacheBreakpointModeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub ttl: Optional<GenResponsesResponseInputTextPromptCacheBreakpointTtlLiteral>,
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
    pub logprobs: Optional<Vec<Box<GenResponsesResponseOutputTextLogprob>>>,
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
pub struct GenResponsesResponseReasoningItemSummary {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseReasoningItemSummaryTypeLiteral,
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
pub struct GenSharedComparisonFilter {
    pub key: String,
    #[serde(rename = "type")]
    pub wireType: GenSharedComparisonFilterTypeLiteral,
    pub value: GenSharedComparisonFilterValueUnion,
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
pub struct GenSharedDecisionInputJSON {
    pub data: GenSharedDecisionInputJSONDataUnion,
    #[serde(rename = "type")]
    pub wireType: GenSharedDecisionInputJSONTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedDecisionQuestionInputImage {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenSharedDecisionQuestionInputImageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenSharedDecisionQuestionInputImageDetailLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedDecisionQuestionInputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenSharedDecisionQuestionInputTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedErrorObject {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub misalignment: Optional<Box<GenSharedErrorObjectMisalignment>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedErrorObjectMisalignment {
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
    pub steer: Optional<Box<GenSharedErrorObjectMisalignmentSteer>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedErrorObjectMisalignmentSteer {
    pub message: String,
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenSharedParamsDecisionInputJSON {
    pub data: GenSharedParamsDecisionInputJSONDataUnion,
    #[serde(rename = "type")]
    pub wireType: GenSharedParamsDecisionInputJSONTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenSharedParamsFunctionDefinition {
    pub name: String,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub description: Omittable<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub parameters: Omittable<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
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
pub struct GenSharedResponseFormatJSONSchema {
    #[serde(rename = "json_schema")]
    pub jsonSchema: Box<GenSharedResponseFormatJsonSchemaJSONSchema>,
    #[serde(rename = "type")]
    pub wireType: GenSharedResponseFormatJSONSchemaTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedResponseFormatJsonSchemaJSONSchema {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub schema: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedResponseFormatTextGrammar {
    pub grammar: String,
    #[serde(rename = "type")]
    pub wireType: GenSharedResponseFormatTextGrammarTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedResponseFormatTextPython {
    #[serde(rename = "type")]
    pub wireType: GenSharedResponseFormatTextPythonTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkill {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "default_version")]
    pub defaultVersion: String,
    pub description: String,
    #[serde(rename = "latest_version")]
    pub latestVersion: String,
    pub name: String,
    pub object: GenSkillObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillList {
    pub data: Vec<Box<GenSkill>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "first_id"
    )]
    pub firstId: Optional<String>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_id"
    )]
    pub lastId: Optional<String>,
    pub object: GenSkillListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsSkillVersion {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub description: String,
    pub name: String,
    pub object: GenSkillsSkillVersionObjectLiteral,
    #[serde(rename = "skill_id")]
    pub skillId: String,
    pub version: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsSkillVersionList {
    pub data: Vec<Box<GenSkillsSkillVersion>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "first_id"
    )]
    pub firstId: Optional<String>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_id"
    )]
    pub lastId: Optional<String>,
    pub object: GenSkillsSkillVersionListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenStaticFileChunkingStrategy {
    #[serde(rename = "chunk_overlap_tokens")]
    pub chunkOverlapTokens: i64,
    #[serde(rename = "max_chunk_size_tokens")]
    pub maxChunkSizeTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenStaticFileChunkingStrategyObject {
    #[serde(rename = "static")]
    pub wireStatic: Box<GenStaticFileChunkingStrategy>,
    #[serde(rename = "type")]
    pub wireType: GenStaticFileChunkingStrategyObjectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenStaticFileChunkingStrategyObjectParam {
    #[serde(rename = "static")]
    pub wireStatic: Box<GenStaticFileChunkingStrategyParam>,
    #[serde(rename = "type")]
    pub wireType: GenStaticFileChunkingStrategyObjectParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenStaticFileChunkingStrategyParam {
    #[serde(rename = "chunk_overlap_tokens")]
    pub chunkOverlapTokens: i64,
    #[serde(rename = "max_chunk_size_tokens")]
    pub maxChunkSizeTokens: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenUpload {
    pub id: String,
    pub bytes: i64,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub filename: String,
    pub object: GenUploadObjectLiteral,
    pub purpose: String,
    pub status: GenUploadStatusLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub file: Optional<Box<GenFileObject>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenUploadsUploadPart {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenUploadsUploadPartObjectLiteral,
    #[serde(rename = "upload_id")]
    pub uploadId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStore {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "file_counts")]
    pub fileCounts: Box<GenVectorStoreFileCounts>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_active_at"
    )]
    pub lastActiveAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub name: String,
    pub object: GenVectorStoreObjectLiteral,
    pub status: GenVectorStoreStatusLiteral,
    #[serde(rename = "usage_bytes")]
    pub usageBytes: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenVectorStoreExpiresAfter>>,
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
pub struct GenVectorStoreDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenVectorStoreDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoreExpiresAfter {
    pub anchor: GenVectorStoreExpiresAfterAnchorLiteral,
    pub days: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoreFileCounts {
    pub cancelled: i64,
    pub completed: i64,
    pub failed: i64,
    #[serde(rename = "in_progress")]
    pub inProgress: i64,
    pub total: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoreSearchResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<BTreeMap<String, GenVectorStoreSearchResponseAttributesEntryUnion>>,
    pub content: Vec<Box<GenVectorStoreSearchResponseContent>>,
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub filename: String,
    pub score: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoreSearchResponseContent {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenVectorStoreSearchResponseContentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicAudioSpeechModel = PublicAudioSpeechModelLiteral;
pub type PublicAudioTranscriptionCreateResponse = PublicAudioTranscriptionCreateResponseUnion;
pub type PublicAudioTranscriptionInclude = PublicAudioTranscriptionIncludeLiteral;
pub type PublicAudioTranscriptionStreamEvent = PublicAudioTranscriptionStreamEventUnion;
pub type PublicAudioTranslationCreateResponse = PublicAudioTranslationCreateResponseUnion;
pub type PublicChatChatCompletionContentPartParam = PublicChatChatCompletionContentPartParamUnion;
pub type PublicChatChatCompletionMessageParam = PublicChatChatCompletionMessageParamUnion;
pub type PublicChatChatCompletionMessageToolCallUnion =
    PublicChatChatCompletionMessageToolCallUnionUnion;
pub type PublicChatChatCompletionModality = PublicChatChatCompletionModalityLiteral;
pub type PublicChatChatCompletionReasoningEffort =
    Option<PublicChatChatCompletionReasoningEffortValueLiteral>;
pub type PublicChatChatCompletionRole = PublicChatChatCompletionRoleLiteral;
pub type PublicChatChatCompletionToolChoiceOptionParam =
    PublicChatChatCompletionToolChoiceOptionParamUnion;
pub type PublicChatChatCompletionToolUnionParam = PublicChatChatCompletionToolUnionParamUnion;
pub type PublicConversationsConversationInputItemParam =
    PublicConversationsConversationInputItemParamUnion;
pub type PublicConversationsConversationItem = PublicConversationsConversationItemUnion;
pub type PublicConversationsInputFileContent = Box<GenResponsesResponseInputFile>;
pub type PublicConversationsInputImageContent = Box<GenResponsesResponseInputImage>;
pub type PublicConversationsInputTextContent = Box<GenResponsesResponseInputText>;
pub type PublicConversationsOutputTextContent = Box<GenResponsesResponseOutputText>;
pub type PublicConversationsRefusalContent = Box<GenResponsesResponseOutputRefusal>;
pub type PublicEmptyAllModels = PublicEmptyAllModelsUnion;
pub type PublicEmptyAudioModel = PublicEmptyAudioModelLiteral;
pub type PublicEmptyAudioResponseFormat = PublicEmptyAudioResponseFormatLiteral;
pub type PublicEmptyChatModel = PublicEmptyChatModelLiteral;
pub type PublicEmptyCustomToolInputFormat = PublicEmptyCustomToolInputFormatUnion;
pub type PublicEmptyDecisionInputPartUnionParam = PublicEmptyDecisionInputPartUnionParamUnion;
pub type PublicEmptyDecisionQuestionInputPart = PublicEmptyDecisionQuestionInputPartUnion;
pub type PublicEmptyEmbeddingModel = PublicEmptyEmbeddingModelLiteral;
pub type PublicEmptyFileChunkingStrategy = PublicEmptyFileChunkingStrategyUnion;
pub type PublicEmptyFileChunkingStrategyParam = PublicEmptyFileChunkingStrategyParamUnion;
pub type PublicEmptyFileContent = String;
pub type PublicEmptyFilePurpose = PublicEmptyFilePurposeLiteral;
pub type PublicEmptyFunctionParameters = BTreeMap<String, Value>;
pub type PublicEmptyImageEditStreamEvent = PublicEmptyImageEditStreamEventUnion;
pub type PublicEmptyImageGenStreamEvent = PublicEmptyImageGenStreamEventUnion;
pub type PublicEmptyImageModel = PublicEmptyImageModelLiteral;
pub type PublicEmptyMetadata = BTreeMap<String, String>;
pub type PublicEmptyModerationModel = PublicEmptyModerationModelLiteral;
pub type PublicEmptyModerationMultiModalInputParam = PublicEmptyModerationMultiModalInputParamUnion;
pub type PublicEmptyOAuthErrorCode = String;
pub type PublicEmptyReasoningEffort = Option<PublicEmptyReasoningEffortValueLiteral>;
pub type PublicEmptyResponsesModel = PublicEmptyResponsesModelUnion;
pub type PublicEmptyVideoModel = String;
impl std::fmt::Debug for GenAudioTranscription {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscription { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionDiarized {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionDiarized { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionDiarizedSegment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionDiarizedSegment { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionDiarizedSegmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionDiarizedSegmentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionDiarizedTaskLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionDiarizedTaskLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionLanguage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionLanguage { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionLogprob { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionSegment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionSegment { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextDoneEventUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextDoneEventUsage { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextDoneEventUsageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextDoneEventUsageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextSegmentEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextSegmentEvent { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionTextSegmentEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionTextSegmentEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionUsageDuration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionUsageDuration { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionUsageDurationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionUsageDurationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionUsageTokens {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionUsageTokens { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionUsageTokensTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionUsageTokensTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionUsageUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionUsageUnion { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionVerbose {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionVerbose { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionVerboseUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionVerboseUsage { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionVerboseUsageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionVerboseUsageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranscriptionWord {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranscriptionWord { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranslation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranslation { .. }")
    }
}
impl std::fmt::Debug for GenAudioTranslationVerbose {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioTranslationVerbose { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoice { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsent { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsentDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsentDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsentDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsentDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsentObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsentObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAutoFileChunkingStrategyParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAutoFileChunkingStrategyParam { .. }")
    }
}
impl std::fmt::Debug for GenAutoFileChunkingStrategyParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAutoFileChunkingStrategyParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatch { .. }")
    }
}
impl std::fmt::Debug for GenBatchError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchError { .. }")
    }
}
impl std::fmt::Debug for GenBatchErrors {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchErrors { .. }")
    }
}
impl std::fmt::Debug for GenBatchObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatchRequestCounts {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchRequestCounts { .. }")
    }
}
impl std::fmt::Debug for GenBatchStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatchUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchUsage { .. }")
    }
}
impl std::fmt::Debug for GenBatchUsageInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchUsageInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenBatchUsageOutputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchUsageOutputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAllowedToolChoiceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAllowedToolChoiceParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAllowedToolChoiceParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAllowedToolChoiceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAllowedToolsParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAllowedToolsParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAllowedToolsParamModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAllowedToolsParamModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAssistantMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAssistantMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAssistantMessageParamAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAssistantMessageParamAudio { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAssistantMessageParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAssistantMessageParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAssistantMessageParamFunctionCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAssistantMessageParamFunctionCall { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAssistantMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAssistantMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAudio { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAudioParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAudioParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAudioParamFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAudioParamFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAudioParamVoiceArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAudioParamVoiceArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAudioParamVoiceID {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAudioParamVoiceID { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAudioParamVoiceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAudioParamVoiceUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChoice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChoice { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChoiceFinishReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChoiceFinishReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChoiceLogprobs {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChoiceLogprobs { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunk {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunk { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkChoice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkChoice { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkChoiceDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkChoiceDelta { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkChoiceDeltaRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkChoiceDeltaRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkChoiceFinishReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkChoiceFinishReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkChoiceLogprobs {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkChoiceLogprobs { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkModeration { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChunkServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChunkServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImage { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageImageURL {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageImageURL { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageImageURLDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageImageURLDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageParamImageURL {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageParamImageURL { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageParamImageURLDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageParamImageURLDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageParamPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageParamPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug
    for GenChatChatCompletionContentPartImageParamPromptCacheBreakpointModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartImageParamPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageParamPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartImageParamPromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImagePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImagePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImagePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartImagePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImagePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImagePromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartImageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartInputAudioParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartInputAudioParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartInputAudioParamInputAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartInputAudioParamInputAudio { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartInputAudioParamInputAudioFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartInputAudioParamInputAudioFormatLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug
    for GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointTtlLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartInputAudioParamPromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartInputAudioParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartInputAudioParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartParamFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartParamFile { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartParamFileFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartParamFileFile { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartParamFilePromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartParamFilePromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartParamFilePromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartParamFilePromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartParamFilePromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartParamFilePromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartParamFileTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartParamFileTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartRefusalParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartRefusalParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartRefusalParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartRefusalParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartText { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartTextParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextParamPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartTextParamPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextParamPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartTextParamPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextParamPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatChatCompletionContentPartTextParamPromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartTextParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartTextPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartTextPromptCacheBreakpointModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartTextPromptCacheBreakpointTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionContentPartTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionContentPartTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionCustomToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionCustomToolParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionCustomToolParamCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionCustomToolParamCustom { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionCustomToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionCustomToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionDeleted { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionDeveloperMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionDeveloperMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionDeveloperMessageParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionDeveloperMessageParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionDeveloperMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionDeveloperMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionCallOptionParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionCallOptionParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionTool { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionToolParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionToolParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionToolParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionToolParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessage { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageAnnotation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageAnnotation { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageAnnotationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageAnnotationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageAnnotationURLCitation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageAnnotationURLCitation { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageCustomToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageCustomToolCall { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageCustomToolCallCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageCustomToolCallCustom { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageCustomToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageCustomToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageFunctionCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageFunctionCall { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageFunctionToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageFunctionToolCall { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageFunctionToolCallFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageFunctionToolCallFunction { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageFunctionToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageFunctionToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionModeration { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceCustomParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceCustomParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceCustomParamCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceCustomParamCustom { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceCustomParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceCustomParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceParamFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceParamFunction { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionPredictionContentParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionPredictionContentParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionPredictionContentParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionPredictionContentParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionPredictionContentParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionPredictionContentParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionStoreMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionStoreMessage { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionStoreMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionStoreMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionSystemMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionSystemMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionSystemMessageParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionSystemMessageParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionSystemMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionSystemMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionTokenLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionTokenLogprob { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionTokenLogprobTopLogprob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionTokenLogprobTopLogprob { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionToolMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionToolMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionToolMessageParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionToolMessageParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionToolMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionToolMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionUserMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionUserMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionUserMessageParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionUserMessageParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionUserMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionUserMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenCompletionUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenCompletionUsage { .. }")
    }
}
impl std::fmt::Debug for GenCompletionUsageCompletionTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenCompletionUsageCompletionTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenCompletionUsagePromptTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenCompletionUsagePromptTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenConversationsComputerScreenshotContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsComputerScreenshotContent { .. }")
    }
}
impl std::fmt::Debug for GenConversationsComputerScreenshotContentDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsComputerScreenshotContentDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsComputerScreenshotContentPromptCacheBreakpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsComputerScreenshotContentPromptCacheBreakpoint { .. }")
    }
}
impl std::fmt::Debug for GenConversationsComputerScreenshotContentPromptCacheBreakpointModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsComputerScreenshotContentPromptCacheBreakpointModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsComputerScreenshotContentPromptCacheBreakpointTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsComputerScreenshotContentPromptCacheBreakpointTtlLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsComputerScreenshotContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsComputerScreenshotContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamApplyPatchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamApplyPatchCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamApplyPatchCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamApplyPatchCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamApplyPatchCallOutputStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamApplyPatchCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamApplyPatchCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamApplyPatchCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamApplyPatchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamApplyPatchCallStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamApplyPatchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamApplyPatchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamCompactionTrigger {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamCompactionTrigger { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamCompactionTriggerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamCompactionTriggerTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamComputerCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamComputerCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamComputerCallOutputAcknowledgedSafetyCheck
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamComputerCallOutputAcknowledgedSafetyCheck { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamComputerCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamComputerCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamComputerCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamComputerCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamFunctionCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamFunctionCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamFunctionCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamFunctionCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamFunctionCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamFunctionCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamImageGenerationCallActionLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamImageGenerationCallActionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamImageGenerationCallBackgroundLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamImageGenerationCallBackgroundLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetails
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetails { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenConversationsConversationInputItemParamImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")} }
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamImageGenerationCallOutputFormatLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamImageGenerationCallOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamImageGenerationCallQualityLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamImageGenerationCallQualityLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamImageGenerationCallStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamImageGenerationCallStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamImageGenerationCallSvgUsage { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamImageGenerationCallTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamItemReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamItemReference { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamItemReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamItemReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamLocalShellCallActionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug
    for GenConversationsConversationInputItemParamLocalShellCallOutputStatusLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamLocalShellCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamLocalShellCallOutputTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamLocalShellCallStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamMcpApprovalRequestTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamMcpApprovalResponseTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMessage { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamProgram { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamShellCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamShellCallOutputStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamToolSearchCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamToolSearchCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamToolSearchCallExecutionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamToolSearchCallExecutionLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamToolSearchCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationInputItemParamToolSearchCallStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationInputItemParamToolSearchCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationInputItemParamToolSearchCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemAdditionalTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemAdditionalTools { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemAdditionalToolsRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemAdditionalToolsRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemAdditionalToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemAdditionalToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCallActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCallBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCallError { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallErrorModerationDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationItemImageGenerationCallErrorModerationDetails { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenConversationsConversationItemImageGenerationCallErrorModerationDetailsModerationStageLiteral { .. }")} }
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenConversationsConversationItemImageGenerationCallOutputFormatLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCallQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCallSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemImageGenerationCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemImageGenerationCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCallAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCallAction { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCallActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCallActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCallOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCallOutput { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCallOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCallOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCallOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCallOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemLocalShellCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemLocalShellCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpApprovalRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpApprovalRequest { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpApprovalRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpApprovalRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpApprovalResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpApprovalResponse { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpApprovalResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpApprovalResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpCall { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpListTools {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpListTools { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpListToolsTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpListToolsTool { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemMcpListToolsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemMcpListToolsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemProgram {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemProgram { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemProgramOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemProgramOutput { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemProgramOutputStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemProgramOutputStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemProgramOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemProgramOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsConversationItemProgramTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsConversationItemProgramTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsMessage { .. }")
    }
}
impl std::fmt::Debug for GenConversationsMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsSummaryTextContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsSummaryTextContent { .. }")
    }
}
impl std::fmt::Debug for GenConversationsSummaryTextContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsSummaryTextContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenConversationsTextContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsTextContent { .. }")
    }
}
impl std::fmt::Debug for GenConversationsTextContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenConversationsTextContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenCreateEmbeddingResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenCreateEmbeddingResponse { .. }")
    }
}
impl std::fmt::Debug for GenCreateEmbeddingResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenCreateEmbeddingResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenCreateEmbeddingResponseUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenCreateEmbeddingResponseUsage { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputImageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputImageParam { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputImageParamDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputImageParamDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputImageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputImageParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputMessageParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputMessageParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputMessageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputMessageParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputTextParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputTextParam { .. }")
    }
}
impl std::fmt::Debug for GenDecisionInputTextParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionInputTextParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenDecisionPromptCacheBreakpointParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionPromptCacheBreakpointParam { .. }")
    }
}
impl std::fmt::Debug for GenDecisionPromptCacheBreakpointParamModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecisionPromptCacheBreakpointParamModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEmbedding {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEmbedding { .. }")
    }
}
impl std::fmt::Debug for GenEmbeddingObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEmbeddingObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalCustomDataSourceConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalCustomDataSourceConfig { .. }")
    }
}
impl std::fmt::Debug for GenEvalCustomDataSourceConfigTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalCustomDataSourceConfigTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalStoredCompletionsDataSourceConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalStoredCompletionsDataSourceConfig { .. }")
    }
}
impl std::fmt::Debug for GenEvalStoredCompletionsDataSourceConfigTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalStoredCompletionsDataSourceConfigTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFileDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileDeleted { .. }")
    }
}
impl std::fmt::Debug for GenFileDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFileObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileObject { .. }")
    }
}
impl std::fmt::Debug for GenFileObjectObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileObjectObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFileObjectPurposeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileObjectPurposeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFileObjectStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileObjectStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImage { .. }")
    }
}
impl std::fmt::Debug for GenImageEditCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenImageEditCompletedEventBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditCompletedEventBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageEditCompletedEventOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditCompletedEventOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageEditCompletedEventQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditCompletedEventQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageEditCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageEditCompletedEventUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditCompletedEventUsage { .. }")
    }
}
impl std::fmt::Debug for GenImageEditCompletedEventUsageInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditCompletedEventUsageInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenImageEditPartialImageEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditPartialImageEvent { .. }")
    }
}
impl std::fmt::Debug for GenImageEditPartialImageEventBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditPartialImageEventBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageEditPartialImageEventOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditPartialImageEventOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageEditPartialImageEventQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditPartialImageEventQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageEditPartialImageEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageEditPartialImageEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenImageGenCompletedEventBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenCompletedEventBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenCompletedEventOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenCompletedEventOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenCompletedEventQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenCompletedEventQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenCompletedEventUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenCompletedEventUsage { .. }")
    }
}
impl std::fmt::Debug for GenImageGenCompletedEventUsageInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenCompletedEventUsageInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenImageGenPartialImageEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenPartialImageEvent { .. }")
    }
}
impl std::fmt::Debug for GenImageGenPartialImageEventBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenPartialImageEventBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenPartialImageEventOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenPartialImageEventOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenPartialImageEventQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenPartialImageEventQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenPartialImageEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenPartialImageEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponse { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponseBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponseBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponseOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponseOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponseQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponseQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponseSvgUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponseSvgUsage { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponseUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponseUsage { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponseUsageInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponseUsageInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponseUsageOutputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponseUsageOutputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenModel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModel { .. }")
    }
}
impl std::fmt::Debug for GenModelDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModelDeleted { .. }")
    }
}
impl std::fmt::Debug for GenModelObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModelObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModeration { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategories {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategories { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypes {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypes { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesHarassmentItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesHarassmentItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesHarassmentThreateningItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenModerationCategoryAppliedInputTypesHarassmentThreateningItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesHateItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesHateItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesHateThreateningItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesHateThreateningItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesIllicitItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesIllicitItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesIllicitViolentItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesIllicitViolentItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesSelfHarmInstructionsItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenModerationCategoryAppliedInputTypesSelfHarmInstructionsItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesSelfHarmIntentItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesSelfHarmIntentItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesSelfHarmItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesSelfHarmItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesSexualItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesSexualItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesSexualMinorsItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesSexualMinorsItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesViolenceGraphicItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesViolenceGraphicItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryAppliedInputTypesViolenceItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryAppliedInputTypesViolenceItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationCategoryScores {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCategoryScores { .. }")
    }
}
impl std::fmt::Debug for GenModerationCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenModerationImageURLInputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationImageURLInputParam { .. }")
    }
}
impl std::fmt::Debug for GenModerationImageURLInputParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationImageURLInputParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenModerationImageUrlInputParamImageURL {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationImageUrlInputParamImageURL { .. }")
    }
}
impl std::fmt::Debug for GenModerationTextInputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationTextInputParam { .. }")
    }
}
impl std::fmt::Debug for GenModerationTextInputParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationTextInputParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenOtherFileChunkingStrategyObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenOtherFileChunkingStrategyObject { .. }")
    }
}
impl std::fmt::Debug for GenOtherFileChunkingStrategyObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenOtherFileChunkingStrategyObjectTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCompactionItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItem { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCompactionItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactionItemTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFunctionToolCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionToolCallItem { .. }")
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
impl std::fmt::Debug for GenResponsesResponseFunctionWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseFunctionWebSearch { .. }")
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
impl std::fmt::Debug for GenResponsesResponseInputFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputFile { .. }")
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
impl std::fmt::Debug for GenResponsesResponseInputImageDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputImageDetailLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputText { .. }")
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
impl std::fmt::Debug for GenSharedComparisonFilterValueArm4ItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedComparisonFilterValueArm4ItemUnion { .. }")
    }
}
impl std::fmt::Debug for GenSharedComparisonFilterValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedComparisonFilterValueUnion { .. }")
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
impl std::fmt::Debug for GenSharedDecisionInputJSON {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionInputJSON { .. }")
    }
}
impl std::fmt::Debug for GenSharedDecisionInputJSONDataUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionInputJSONDataUnion { .. }")
    }
}
impl std::fmt::Debug for GenSharedDecisionInputJSONTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionInputJSONTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedDecisionQuestionInputImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionQuestionInputImage { .. }")
    }
}
impl std::fmt::Debug for GenSharedDecisionQuestionInputImageDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionQuestionInputImageDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedDecisionQuestionInputImageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionQuestionInputImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedDecisionQuestionInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionQuestionInputText { .. }")
    }
}
impl std::fmt::Debug for GenSharedDecisionQuestionInputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedDecisionQuestionInputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedErrorObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedErrorObject { .. }")
    }
}
impl std::fmt::Debug for GenSharedErrorObjectMisalignment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedErrorObjectMisalignment { .. }")
    }
}
impl std::fmt::Debug for GenSharedErrorObjectMisalignmentSteer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedErrorObjectMisalignmentSteer { .. }")
    }
}
impl std::fmt::Debug for GenSharedFunctionDefinition {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedFunctionDefinition { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsDecisionInputJSON {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsDecisionInputJSON { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsDecisionInputJSONDataUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsDecisionInputJSONDataUnion { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsDecisionInputJSONTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsDecisionInputJSONTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsFunctionDefinition {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsFunctionDefinition { .. }")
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
impl std::fmt::Debug for GenSharedResponseFormatJSONSchema {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatJSONSchema { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatJSONSchemaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatJSONSchemaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatJsonSchemaJSONSchema {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatJsonSchemaJSONSchema { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatText { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatTextGrammar {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatTextGrammar { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatTextGrammarTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatTextGrammarTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatTextPython {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatTextPython { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatTextPythonTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatTextPythonTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedResponseFormatTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkill {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkill { .. }")
    }
}
impl std::fmt::Debug for GenSkillList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillList { .. }")
    }
}
impl std::fmt::Debug for GenSkillListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkillObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkillsSkillVersion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsSkillVersion { .. }")
    }
}
impl std::fmt::Debug for GenSkillsSkillVersionList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsSkillVersionList { .. }")
    }
}
impl std::fmt::Debug for GenSkillsSkillVersionListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsSkillVersionListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkillsSkillVersionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsSkillVersionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategy { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategyObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategyObject { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategyObjectParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategyObjectParam { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategyObjectParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategyObjectParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategyObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategyObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategyParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategyParam { .. }")
    }
}
impl std::fmt::Debug for GenUpload {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUpload { .. }")
    }
}
impl std::fmt::Debug for GenUploadObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenUploadStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenUploadsUploadPart {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadsUploadPart { .. }")
    }
}
impl std::fmt::Debug for GenUploadsUploadPartObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadsUploadPartObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStore {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStore { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreDeleted { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreFileCounts {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreFileCounts { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchResponse { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchResponseAttributesEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchResponseAttributesEntryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchResponseContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchResponseContent { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchResponseContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchResponseContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicAudioSpeechModelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicAudioSpeechModelLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicAudioTranscriptionCreateResponseUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicAudioTranscriptionCreateResponseUnion { .. }")
    }
}
impl std::fmt::Debug for PublicAudioTranscriptionIncludeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicAudioTranscriptionIncludeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicAudioTranscriptionStreamEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicAudioTranscriptionStreamEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicAudioTranslationCreateResponseUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicAudioTranslationCreateResponseUnion { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionContentPartParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionContentPartParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionMessageParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionMessageParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionMessageToolCallUnionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionMessageToolCallUnionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionModalityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionModalityLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionToolChoiceOptionParamArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionToolChoiceOptionParamArm0Literal { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionToolChoiceOptionParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionToolChoiceOptionParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicChatChatCompletionToolUnionParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicChatChatCompletionToolUnionParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicConversationsConversationInputItemParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicConversationsConversationInputItemParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicConversationsConversationItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicConversationsConversationItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyAllModelsArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyAllModelsArm1Literal { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyAllModelsArm2Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyAllModelsArm2Literal { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyAllModelsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyAllModelsUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyAudioModelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyAudioModelLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyAudioResponseFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyAudioResponseFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyChatModelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyChatModelLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyCustomToolInputFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyCustomToolInputFormatUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyDecisionInputPartUnionParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyDecisionInputPartUnionParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyDecisionQuestionInputPartUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyDecisionQuestionInputPartUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyEmbeddingModelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyEmbeddingModelLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyFileChunkingStrategyParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyFileChunkingStrategyParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyFileChunkingStrategyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyFileChunkingStrategyUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyFilePurposeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyFilePurposeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyImageEditStreamEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyImageEditStreamEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyImageGenStreamEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyImageGenStreamEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyImageModelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyImageModelLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyModerationModelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyModerationModelLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyModerationMultiModalInputParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyModerationMultiModalInputParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyResponsesModelArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyResponsesModelArm1Literal { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyResponsesModelArm2Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyResponsesModelArm2Literal { .. }")
    }
}
impl std::fmt::Debug for PublicEmptyResponsesModelUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicEmptyResponsesModelUnion { .. }")
    }
}
