// Deterministic source-derived bindings; see docs/StrictStableRouteContracts.json.
use crate::IndexedRequestModule::{IndexedRoute, PrepareIndexed};
use crate::Models::Optional;
use crate::{Client, Error, IndexedList, IndexedPage, IndexedRequest, RequiredNullable, SseStream};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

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
pub enum GenAutoFileChunkingStrategyParamTypeLiteral {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBatchCreateParamsOutputExpiresAfterAnchorLiteral {
    #[serde(rename = "created_at")]
    CreatedAt,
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
pub enum GenBatchesCreateRequestCompletionWindowLiteral {
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBatchesCreateRequestEndpointLiteral {
    #[serde(rename = "/v1/responses")]
    V1Responses,
    #[serde(rename = "/v1/chat/completions")]
    V1ChatCompletions,
    #[serde(rename = "/v1/embeddings")]
    V1Embeddings,
    #[serde(rename = "/v1/completions")]
    V1Completions,
    #[serde(rename = "/v1/moderations")]
    V1Moderations,
    #[serde(rename = "/v1/images/generations")]
    V1ImagesGenerations,
    #[serde(rename = "/v1/images/edits")]
    V1ImagesEdits,
    #[serde(rename = "/v1/videos")]
    V1Videos,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionAllowedToolChoiceParamTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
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
pub enum GenChatChatCompletionDeletedObjectLiteral {
    #[serde(rename = "chat.completion.deleted")]
    ChatCompletionDeleted,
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
pub enum GenChatCompletionCreateParamsModerationPolicyInputModeLiteral {
    #[serde(rename = "score")]
    Score,
    #[serde(rename = "block")]
    Block,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionCreateParamsModerationPolicyOutputModeLiteral {
    #[serde(rename = "score")]
    Score,
    #[serde(rename = "block")]
    Block,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionCreateParamsPromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionCreateParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionCreateParamsWebSearchOptionsSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionCreateParamsWebSearchOptionsUserLocationTypeLiteral {
    #[serde(rename = "approximate")]
    Approximate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionsCreateRequestFunctionCallArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionsCreateRequestModalitiesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionsCreateRequestModelArm1Literal {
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
pub enum GenChatCompletionsCreateRequestPromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionsCreateRequestReasoningEffortValueLiteral {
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
pub enum GenChatCompletionsCreateRequestServiceTierLiteral {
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
pub enum GenChatCompletionsCreateRequestToolChoiceArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionsCreateRequestVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatCompletionsMessagesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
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
pub enum GenFilesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionListResponseObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionsListRequestOrderLiteral {
    #[serde(rename = "ascending")]
    Ascending,
    #[serde(rename = "descending")]
    Descending,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionsRetrieveRequestOrderLiteral {
    #[serde(rename = "ascending")]
    Ascending,
    #[serde(rename = "descending")]
    Descending,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobEventLevelLiteral {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobEventObjectLiteral {
    #[serde(rename = "fine_tuning.job.event")]
    FineTuningJobEvent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobEventTypeLiteral {
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "metrics")]
    Metrics,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobMethodTypeLiteral {
    #[serde(rename = "supervised")]
    Supervised,
    #[serde(rename = "dpo")]
    Dpo,
    #[serde(rename = "reinforcement")]
    Reinforcement,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobObjectLiteral {
    #[serde(rename = "fine_tuning.job")]
    FineTuningJob,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobStatusLiteral {
    #[serde(rename = "validating_files")]
    ValidatingFiles,
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral {
    #[serde(rename = "wandb")]
    Wandb,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningJobCreateParamsHyperparametersBatchSizeArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningJobCreateParamsHyperparametersNEpochsArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningJobCreateParamsIntegrationTypeLiteral {
    #[serde(rename = "wandb")]
    Wandb,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningJobCreateParamsMethodTypeLiteral {
    #[serde(rename = "supervised")]
    Supervised,
    #[serde(rename = "dpo")]
    Dpo,
    #[serde(rename = "reinforcement")]
    Reinforcement,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningJobsFineTuningJobCheckpointObjectLiteral {
    #[serde(rename = "fine_tuning.job.checkpoint")]
    FineTuningJobCheckpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningReinforcementHyperparametersParamReasoningEffortLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningReinforcementHyperparametersReasoningEffortLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersMultiGraderParamTypeLiteral {
    #[serde(rename = "multi")]
    Multi,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersMultiGraderTypeLiteral {
    #[serde(rename = "multi")]
    Multi,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersPythonGraderParamTypeLiteral {
    #[serde(rename = "python")]
    Python,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersPythonGraderTypeLiteral {
    #[serde(rename = "python")]
    Python,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersScoreModelGraderParamTypeLiteral {
    #[serde(rename = "score_model")]
    ScoreModel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersScoreModelGraderTypeLiteral {
    #[serde(rename = "score_model")]
    ScoreModel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersStringCheckGraderOperationLiteral {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "like")]
    Like,
    #[serde(rename = "ilike")]
    Ilike,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersStringCheckGraderParamOperationLiteral {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "like")]
    Like,
    #[serde(rename = "ilike")]
    Ilike,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersStringCheckGraderParamTypeLiteral {
    #[serde(rename = "string_check")]
    StringCheck,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersStringCheckGraderTypeLiteral {
    #[serde(rename = "string_check")]
    StringCheck,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersTextSimilarityGraderEvaluationMetricLiteral {
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "fuzzy_match")]
    FuzzyMatch,
    #[serde(rename = "bleu")]
    Bleu,
    #[serde(rename = "gleu")]
    Gleu,
    #[serde(rename = "meteor")]
    Meteor,
    #[serde(rename = "rouge_1")]
    Rouge1,
    #[serde(rename = "rouge_2")]
    Rouge2,
    #[serde(rename = "rouge_3")]
    Rouge3,
    #[serde(rename = "rouge_4")]
    Rouge4,
    #[serde(rename = "rouge_5")]
    Rouge5,
    #[serde(rename = "rouge_l")]
    RougeL,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersTextSimilarityGraderParamEvaluationMetricLiteral {
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "fuzzy_match")]
    FuzzyMatch,
    #[serde(rename = "bleu")]
    Bleu,
    #[serde(rename = "gleu")]
    Gleu,
    #[serde(rename = "meteor")]
    Meteor,
    #[serde(rename = "rouge_1")]
    Rouge1,
    #[serde(rename = "rouge_2")]
    Rouge2,
    #[serde(rename = "rouge_3")]
    Rouge3,
    #[serde(rename = "rouge_4")]
    Rouge4,
    #[serde(rename = "rouge_5")]
    Rouge5,
    #[serde(rename = "rouge_l")]
    RougeL,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersTextSimilarityGraderParamTypeLiteral {
    #[serde(rename = "text_similarity")]
    TextSimilarity,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersTextSimilarityGraderTypeLiteral {
    #[serde(rename = "text_similarity")]
    TextSimilarity,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImageGenerateParamsSvgReasoningEffortLiteral {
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
pub enum GenImagesGenerateRequestBackgroundLiteral {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImagesGenerateRequestComplexityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImagesGenerateRequestModelArm1Literal {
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
pub enum GenImagesGenerateRequestModerationLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImagesGenerateRequestOutputFormatLiteral {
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
pub enum GenImagesGenerateRequestQualityLiteral {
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
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "hd")]
    Hd,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImagesGenerateRequestResponseFormatLiteral {
    #[serde(rename = "url")]
    Url,
    #[serde(rename = "b64_json")]
    B64Json,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenImagesGenerateRequestStyleLiteral {
    #[serde(rename = "vivid")]
    Vivid,
    #[serde(rename = "natural")]
    Natural,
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
pub enum GenModerationsCreateRequestModelArm1Literal {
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
pub enum GenOtherFileChunkingStrategyObjectTypeLiteral {
    #[serde(rename = "other")]
    Other,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCompactRequestPromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCompactRequestServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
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
pub enum GenResponsesCreateRequestIncludeItemLiteral {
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
pub enum GenResponsesCreateRequestModelArm2Literal {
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
pub enum GenResponsesCreateRequestPromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesCreateRequestServiceTierValueLiteral {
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
pub enum GenResponsesCreateRequestTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInputItemsListRequestIncludeItemLiteral {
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
pub enum GenResponsesInputItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInputTokenCountParamsTextVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInputTokenCountParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral
{
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInputTokenCountResponseObjectLiteral {
    #[serde(rename = "response.input_tokens")]
    ResponseInputTokens,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesInputTokensCountRequestTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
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
pub enum GenResponsesResponseCompactParamsImageContextCompressionLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCompactParamsPromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCompactParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsBackgroundOptionsCompletionWindowLiteral {
    #[serde(rename = "soonest")]
    Soonest,
    #[serde(rename = "2h")]
    Value2h,
    #[serde(rename = "8h")]
    Value8h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsImageContextCompressionLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsModerationPolicyInputModeLiteral {
    #[serde(rename = "score")]
    Score,
    #[serde(rename = "block")]
    Block,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsModerationPolicyOutputModeLiteral {
    #[serde(rename = "score")]
    Score,
    #[serde(rename = "block")]
    Block,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsPromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseCreateParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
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
pub enum GenResponsesResponseTextConfigParamVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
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
pub enum GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesResponseTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesRetrieveRequestIncludeItemLiteral {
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
pub enum GenResponsesToolChoiceAllowedModeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceAllowedParamModeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceAllowedParamTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceAllowedTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceApplyPatchParamTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceApplyPatchTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceCustomParamTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceCustomTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceFunctionParamTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceMcpParamTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceShellParamTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceShellTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenResponsesToolChoiceTypesParamTypeLiteral {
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
pub enum GenSharedParamsComparisonFilterTypeLiteral {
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
pub enum GenSharedParamsCompoundFilterTypeLiteral {
    #[serde(rename = "and")]
    And,
    #[serde(rename = "or")]
    Or,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsReasoningEffortValueLiteral {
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
pub enum GenSharedParamsReasoningExperimentalPersistentDeadlineLiteral {
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsResponseFormatJSONObjectTypeLiteral {
    #[serde(rename = "json_object")]
    JsonObject,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsResponseFormatJSONSchemaTypeLiteral {
    #[serde(rename = "json_schema")]
    JsonSchema,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSharedParamsResponseFormatTextTypeLiteral {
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
pub enum GenUploadCreateParamsExpiresAfterAnchorLiteral {
    #[serde(rename = "created_at")]
    CreatedAt,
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
pub enum GenUploadsCreateRequestPurposeLiteral {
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
pub enum GenVectorStoreCreateParamsExpiresAfterAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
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
pub enum GenVectorStoreSearchParamsRankingOptionsRankerLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default-2024-11-15")]
    Default20241115,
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
pub enum GenVectorStoreUpdateParamsExpiresAfterAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresFileBatchesListFilesRequestFilterLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresFileBatchesListFilesRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresFilesListRequestFilterLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresFilesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileBatchObjectLiteral {
    #[serde(rename = "vector_store.files_batch")]
    VectorStoreFilesBatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileBatchStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileDeletedObjectLiteral {
    #[serde(rename = "vector_store.file.deleted")]
    VectorStoreFileDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileLastErrorCodeLiteral {
    #[serde(rename = "server_error")]
    ServerError,
    #[serde(rename = "unsupported_file")]
    UnsupportedFile,
    #[serde(rename = "invalid_file")]
    InvalidFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileObjectLiteral {
    #[serde(rename = "vector_store.file")]
    VectorStoreFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenChatChatCompletionPredictionContentParamContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenChatCompletionsCreateRequestFunctionCallUnion {
    Alternative1(GenChatCompletionsCreateRequestFunctionCallArm0Literal),
    Alternative2(Box<GenChatChatCompletionFunctionCallOptionParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenChatCompletionsCreateRequestModelUnion {
    Alternative1(String),
    Alternative2(GenChatCompletionsCreateRequestModelArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenChatCompletionsCreateRequestResponseFormatUnion {
    Alternative1(Box<GenSharedParamsResponseFormatText>),
    Alternative2(Box<GenSharedParamsResponseFormatJSONSchema>),
    Alternative3(Box<GenSharedParamsResponseFormatJSONObject>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenChatCompletionsCreateRequestStopUnion {
    Alternative1(String),
    Alternative2(Vec<String>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenChatCompletionsCreateRequestToolChoiceUnion {
    Alternative1(GenChatCompletionsCreateRequestToolChoiceArm0Literal),
    Alternative2(Box<GenChatChatCompletionAllowedToolChoiceParam>),
    Alternative3(Box<GenChatChatCompletionNamedToolChoiceParam>),
    Alternative4(Box<GenChatChatCompletionNamedToolChoiceCustomParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningAlphaGraderValidateResponseGraderUnion {
    Alternative1(Box<GenGradersStringCheckGrader>),
    Alternative2(Box<GenGradersTextSimilarityGrader>),
    Alternative3(Box<GenGradersPythonGrader>),
    Alternative4(Box<GenGradersScoreModelGrader>),
    Alternative5(Box<GenGradersMultiGrader>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningAlphaGradersRunRequestGraderUnion {
    Alternative1(Box<GenGradersStringCheckGraderParam>),
    Alternative2(Box<GenGradersTextSimilarityGraderParam>),
    Alternative3(Box<GenGradersPythonGraderParam>),
    Alternative4(Box<GenGradersScoreModelGraderParam>),
    Alternative5(Box<GenGradersMultiGraderParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningAlphaGradersValidateRequestGraderUnion {
    Alternative1(Box<GenGradersStringCheckGraderParam>),
    Alternative2(Box<GenGradersTextSimilarityGraderParam>),
    Alternative3(Box<GenGradersPythonGraderParam>),
    Alternative4(Box<GenGradersScoreModelGraderParam>),
    Alternative5(Box<GenGradersMultiGraderParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningFineTuningJobHyperparametersBatchSizeUnion {
    Alternative1(GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal),
    Alternative2(i64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion {
    Alternative1(GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal),
    Alternative2(f64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningFineTuningJobHyperparametersNEpochsUnion {
    Alternative1(GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal),
    Alternative2(i64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningJobCreateParamsHyperparametersBatchSizeUnion {
    Alternative1(GenFineTuningJobCreateParamsHyperparametersBatchSizeArm0Literal),
    Alternative2(i64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierUnion {
    Alternative1(GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierArm0Literal),
    Alternative2(f64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenFineTuningJobCreateParamsHyperparametersNEpochsUnion {
    Alternative1(GenFineTuningJobCreateParamsHyperparametersNEpochsArm0Literal),
    Alternative2(i64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenImagesGenerateRequestModelUnion {
    Alternative1(String),
    Alternative2(GenImagesGenerateRequestModelArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenModerationsCreateRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<String>),
    Alternative3(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenModerationsCreateRequestModelUnion {
    Alternative1(String),
    Alternative2(GenModerationsCreateRequestModelArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenResponsesCompactRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenResponsesCreateRequestConversationUnion {
    Alternative1(String),
    Alternative2(Box<GenResponsesResponseConversationParamParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenResponsesCreateRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenResponsesInputTokensCountRequestConversationUnion {
    Alternative1(String),
    Alternative2(Box<GenResponsesResponseConversationParamParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenResponsesInputTokensCountRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenResponsesResponseInstructionsUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenResponsesResponsePromptCacheDiagnosticsUnion {
    Alternative1(Box<GenResponsesResponsePromptCacheDiagnosticsCacheMiss>),
    Alternative2(Box<GenResponsesResponsePromptCacheDiagnosticsCacheHit>),
    Alternative3(Box<GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound>),
    Alternative4(Box<GenResponsesResponsePromptCacheDiagnosticsUnavailable>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoreSearchResponseAttributesEntryUnion {
    Alternative1(String),
    Alternative2(f64),
    Alternative3(bool),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresCreateRequestChunkingStrategyUnion {
    Alternative1(Box<GenAutoFileChunkingStrategyParam>),
    Alternative2(Box<GenStaticFileChunkingStrategyObjectParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresFileBatchesCreateRequestAttributesEntryUnion {
    Alternative1(String),
    Alternative2(f64),
    Alternative3(bool),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresFileBatchesCreateRequestChunkingStrategyUnion {
    Alternative1(Box<GenAutoFileChunkingStrategyParam>),
    Alternative2(Box<GenStaticFileChunkingStrategyObjectParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresFilesCreateRequestAttributesEntryUnion {
    Alternative1(String),
    Alternative2(f64),
    Alternative3(bool),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresFilesCreateRequestChunkingStrategyUnion {
    Alternative1(Box<GenAutoFileChunkingStrategyParam>),
    Alternative2(Box<GenStaticFileChunkingStrategyObjectParam>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresFilesUpdateRequestAttributesEntryUnion {
    Alternative1(String),
    Alternative2(f64),
    Alternative3(bool),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresSearchRequestFiltersUnion {
    Alternative1(Box<GenSharedParamsComparisonFilter>),
    Alternative2(Box<GenSharedParamsCompoundFilter>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresSearchRequestQueryUnion {
    Alternative1(String),
    Alternative2(Vec<String>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresVectorStoreFileAttributesEntryUnion {
    Alternative1(String),
    Alternative2(f64),
    Alternative3(bool),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenVectorStoresVectorStoreFileChunkingStrategyUnion {
    Alternative1(Box<GenStaticFileChunkingStrategyObject>),
    Alternative2(Box<GenOtherFileChunkingStrategyObject>),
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
pub struct GenBatchCreateParamsOutputExpiresAfter {
    pub anchor: GenBatchCreateParamsOutputExpiresAfterAnchorLiteral,
    pub seconds: i64,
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
pub struct GenChatChatCompletionAllowedToolChoiceParam {
    #[serde(rename = "allowed_tools")]
    pub allowedTools: Value,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionAllowedToolChoiceParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionAudioParam {
    pub format: GenChatChatCompletionAudioParamFormatLiteral,
    pub voice: Value,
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
pub struct GenChatChatCompletionDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenChatChatCompletionDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionFunctionCallOptionParam {
    pub name: String,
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
pub struct GenChatChatCompletionModeration {
    pub input: Value,
    pub output: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionNamedToolChoiceCustomParam {
    pub custom: Value,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionNamedToolChoiceCustomParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionNamedToolChoiceParam {
    pub function: Value,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionNamedToolChoiceParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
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
    pub id: String,
    #[serde(rename = "content_parts")]
    pub contentParts: RequiredNullable<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionStreamOptionsParam {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_obfuscation"
    )]
    pub includeObfuscation: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_usage"
    )]
    pub includeUsage: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsFunction {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsModeration {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub policy: Optional<Box<GenChatCompletionCreateParamsModerationPolicy>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsModerationPolicy {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Box<GenChatCompletionCreateParamsModerationPolicyInput>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenChatCompletionCreateParamsModerationPolicyOutput>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsModerationPolicyInput {
    pub mode: GenChatCompletionCreateParamsModerationPolicyInputModeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsModerationPolicyOutput {
    pub mode: GenChatCompletionCreateParamsModerationPolicyOutputModeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsPromptCacheOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<GenChatCompletionCreateParamsPromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenChatCompletionCreateParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsWebSearchOptions {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "search_context_size"
    )]
    pub searchContextSize:
        Option<GenChatCompletionCreateParamsWebSearchOptionsSearchContextSizeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_location"
    )]
    pub userLocation: Optional<Box<GenChatCompletionCreateParamsWebSearchOptionsUserLocation>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsWebSearchOptionsUserLocation {
    pub approximate: Box<GenChatCompletionCreateParamsWebSearchOptionsUserLocationApproximate>,
    #[serde(rename = "type")]
    pub wireType: GenChatCompletionCreateParamsWebSearchOptionsUserLocationTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionCreateParamsWebSearchOptionsUserLocationApproximate {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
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
pub struct GenFineTuningAlphaGraderRunResponse {
    pub metadata: Box<GenFineTuningAlphaGraderRunResponseMetadata>,
    #[serde(rename = "model_grader_token_usage_per_model")]
    pub apiModelGraderTokenUsagePerModel: BTreeMap<String, Value>,
    pub reward: f64,
    #[serde(rename = "sub_rewards")]
    pub subRewards: BTreeMap<String, Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGraderRunResponseMetadata {
    pub errors: Box<GenFineTuningAlphaGraderRunResponseMetadataErrors>,
    #[serde(rename = "execution_time")]
    pub executionTime: f64,
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sampled_model_name"
    )]
    pub sampledModelName: Optional<String>,
    pub scores: BTreeMap<String, Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "token_usage"
    )]
    pub tokenUsage: Optional<i64>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGraderRunResponseMetadataErrors {
    #[serde(rename = "formula_parse_error")]
    pub formulaParseError: bool,
    #[serde(rename = "invalid_variable_error")]
    pub invalidVariableError: bool,
    #[serde(rename = "model_grader_parse_error")]
    pub apiModelGraderParseError: bool,
    #[serde(rename = "model_grader_refusal_error")]
    pub apiModelGraderRefusalError: bool,
    #[serde(rename = "model_grader_server_error")]
    pub apiModelGraderServerError: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "model_grader_server_error_details"
    )]
    pub apiModelGraderServerErrorDetails: Optional<String>,
    #[serde(rename = "other_error")]
    pub otherError: bool,
    #[serde(rename = "python_grader_runtime_error")]
    pub pythonGraderRuntimeError: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "python_grader_runtime_error_details"
    )]
    pub pythonGraderRuntimeErrorDetails: Optional<String>,
    #[serde(rename = "python_grader_server_error")]
    pub pythonGraderServerError: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "python_grader_server_error_type"
    )]
    pub pythonGraderServerErrorType: Optional<String>,
    #[serde(rename = "sample_parse_error")]
    pub sampleParseError: bool,
    #[serde(rename = "truncated_observation_error")]
    pub truncatedObservationError: bool,
    #[serde(rename = "unresponsive_reward_error")]
    pub unresponsiveRewardError: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGraderValidateResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub grader: Optional<GenFineTuningAlphaGraderValidateResponseGraderUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionCreateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionListResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenFineTuningCheckpointsPermissionListResponseObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionRetrieveResponse {
    pub data: Vec<Box<GenFineTuningCheckpointsPermissionRetrieveResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    pub object: GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "first_id"
    )]
    pub firstId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_id"
    )]
    pub lastId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionRetrieveResponseData {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningDpoHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub beta: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningDpoHyperparametersParam {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "batch_size"
    )]
    pub batchSize: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub beta: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "n_epochs")]
    pub nEpochs: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningDpoMethod {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub hyperparameters: Optional<Box<GenFineTuningDpoHyperparameters>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningDpoMethodParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<Box<GenFineTuningDpoHyperparametersParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJob {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenFineTuningFineTuningJobError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "fine_tuned_model"
    )]
    pub fineTunedModel: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "finished_at"
    )]
    pub finishedAt: Optional<i64>,
    pub hyperparameters: Box<GenFineTuningFineTuningJobHyperparameters>,
    pub model: String,
    pub object: GenFineTuningFineTuningJobObjectLiteral,
    #[serde(rename = "organization_id")]
    pub organizationId: String,
    #[serde(rename = "result_files")]
    pub resultFiles: Vec<String>,
    pub seed: i64,
    pub status: GenFineTuningFineTuningJobStatusLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "trained_tokens"
    )]
    pub trainedTokens: Optional<i64>,
    #[serde(rename = "training_file")]
    pub trainingFile: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "validation_file"
    )]
    pub validationFile: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "estimated_finish"
    )]
    pub estimatedFinish: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub integrations: Optional<Vec<Box<GenFineTuningFineTuningJobWandbIntegrationObject>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub method: Optional<Box<GenFineTuningFineTuningJobMethod>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobError {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub level: GenFineTuningFineTuningJobEventLevelLiteral,
    pub message: String,
    pub object: GenFineTuningFineTuningJobEventObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenFineTuningFineTuningJobEventTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<GenFineTuningFineTuningJobHyperparametersBatchSizeUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier:
        Optional<GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<GenFineTuningFineTuningJobHyperparametersNEpochsUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobMethod {
    #[serde(rename = "type")]
    pub wireType: GenFineTuningFineTuningJobMethodTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub dpo: Optional<Box<GenFineTuningDpoMethod>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reinforcement: Optional<Box<GenFineTuningReinforcementMethod>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub supervised: Optional<Box<GenFineTuningSupervisedMethod>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobWandbIntegration {
    pub project: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub entity: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tags: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobWandbIntegrationObject {
    #[serde(rename = "type")]
    pub wireType: GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral,
    pub wandb: Box<GenFineTuningFineTuningJobWandbIntegration>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobCreateParamsHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "batch_size"
    )]
    pub batchSize: Option<GenFineTuningJobCreateParamsHyperparametersBatchSizeUnion>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier:
        Option<GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierUnion>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "n_epochs")]
    pub nEpochs: Option<GenFineTuningJobCreateParamsHyperparametersNEpochsUnion>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobCreateParamsIntegration {
    #[serde(rename = "type")]
    pub wireType: GenFineTuningJobCreateParamsIntegrationTypeLiteral,
    pub wandb: Box<GenFineTuningJobCreateParamsIntegrationWandb>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobCreateParamsIntegrationWandb {
    pub project: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub entity: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobCreateParamsMethod {
    #[serde(rename = "type")]
    pub wireType: GenFineTuningJobCreateParamsMethodTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpo: Option<Box<GenFineTuningDpoMethodParam>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reinforcement: Option<Box<GenFineTuningReinforcementMethodParam>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supervised: Option<Box<GenFineTuningSupervisedMethodParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsFineTuningJobCheckpoint {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "fine_tuned_model_checkpoint")]
    pub fineTunedModelCheckpoint: String,
    #[serde(rename = "fine_tuning_job_id")]
    pub fineTuningJobId: String,
    pub metrics: Box<GenFineTuningJobsFineTuningJobCheckpointMetrics>,
    pub object: GenFineTuningJobsFineTuningJobCheckpointObjectLiteral,
    #[serde(rename = "step_number")]
    pub stepNumber: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsFineTuningJobCheckpointMetrics {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "full_valid_loss"
    )]
    pub fullValidLoss: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "full_valid_mean_token_accuracy"
    )]
    pub fullValidMeanTokenAccuracy: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub step: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "train_loss"
    )]
    pub trainLoss: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "train_mean_token_accuracy"
    )]
    pub trainMeanTokenAccuracy: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_loss"
    )]
    pub validLoss: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_mean_token_accuracy"
    )]
    pub validMeanTokenAccuracy: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningReinforcementHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "compute_multiplier"
    )]
    pub computeMultiplier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "eval_interval"
    )]
    pub evalInterval: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "eval_samples"
    )]
    pub evalSamples: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort: Optional<GenFineTuningReinforcementHyperparametersReasoningEffortLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningReinforcementHyperparametersParam {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "batch_size"
    )]
    pub batchSize: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "compute_multiplier"
    )]
    pub computeMultiplier: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "eval_interval"
    )]
    pub evalInterval: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "eval_samples"
    )]
    pub evalSamples: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "n_epochs")]
    pub nEpochs: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort:
        Option<GenFineTuningReinforcementHyperparametersParamReasoningEffortLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningReinforcementMethod {
    pub grader: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub hyperparameters: Optional<Box<GenFineTuningReinforcementHyperparameters>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningReinforcementMethodParam {
    pub grader: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<Box<GenFineTuningReinforcementHyperparametersParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningSupervisedHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningSupervisedHyperparametersParam {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "batch_size"
    )]
    pub batchSize: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "n_epochs")]
    pub nEpochs: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningSupervisedMethod {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub hyperparameters: Optional<Box<GenFineTuningSupervisedHyperparameters>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningSupervisedMethodParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<Box<GenFineTuningSupervisedHyperparametersParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersMultiGrader {
    #[serde(rename = "calculate_output")]
    pub calculateOutput: String,
    pub graders: Value,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersMultiGraderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersMultiGraderParam {
    #[serde(rename = "calculate_output")]
    pub calculateOutput: String,
    pub graders: Value,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersMultiGraderParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersPythonGrader {
    pub name: String,
    pub source: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersPythonGraderTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_tag"
    )]
    pub imageTag: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersPythonGraderParam {
    pub name: String,
    pub source: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersPythonGraderParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "image_tag")]
    pub imageTag: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersScoreModelGrader {
    pub input: Vec<Value>,
    pub model: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersScoreModelGraderTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub range: Optional<Vec<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sampling_params"
    )]
    pub samplingParams: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersScoreModelGraderParam {
    pub input: Vec<Value>,
    pub model: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersScoreModelGraderParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<Vec<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "sampling_params"
    )]
    pub samplingParams: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersStringCheckGrader {
    pub input: String,
    pub name: String,
    pub operation: GenGradersStringCheckGraderOperationLiteral,
    pub reference: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersStringCheckGraderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersStringCheckGraderParam {
    pub input: String,
    pub name: String,
    pub operation: GenGradersStringCheckGraderParamOperationLiteral,
    pub reference: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersStringCheckGraderParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersTextSimilarityGrader {
    #[serde(rename = "evaluation_metric")]
    pub evaluationMetric: GenGradersTextSimilarityGraderEvaluationMetricLiteral,
    pub input: String,
    pub name: String,
    pub reference: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersTextSimilarityGraderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersTextSimilarityGraderParam {
    #[serde(rename = "evaluation_metric")]
    pub evaluationMetric: GenGradersTextSimilarityGraderParamEvaluationMetricLiteral,
    pub input: String,
    pub name: String,
    pub reference: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersTextSimilarityGraderParamTypeLiteral,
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
pub struct GenImageGenerateParamsSvg {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenImageGenerateParamsSvgReasoning>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImageGenerateParamsSvgReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenImageGenerateParamsSvgReasoningEffortLiteral>,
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
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "harassment/threatening"
    )]
    pub harassmentThreatening: Option<bool>,
    pub hate: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "hate/threatening"
    )]
    pub hateThreatening: Option<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub illicit: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "illicit/violent"
    )]
    pub illicitViolent: Optional<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "self-harm")]
    pub selfHarm: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "self-harm/instructions"
    )]
    pub selfHarmInstructions: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "self-harm/intent"
    )]
    pub selfHarmIntent: Option<bool>,
    pub sexual: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "sexual/minors"
    )]
    pub sexualMinors: Option<bool>,
    pub violence: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "violence/graphic"
    )]
    pub violenceGraphic: Option<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModerationCategoryAppliedInputTypes {
    pub harassment: Vec<GenModerationCategoryAppliedInputTypesHarassmentItemLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "harassment/threatening"
    )]
    pub harassmentThreatening:
        Option<Vec<GenModerationCategoryAppliedInputTypesHarassmentThreateningItemLiteral>>,
    pub hate: Vec<GenModerationCategoryAppliedInputTypesHateItemLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "hate/threatening"
    )]
    pub hateThreatening:
        Option<Vec<GenModerationCategoryAppliedInputTypesHateThreateningItemLiteral>>,
    pub illicit: Vec<GenModerationCategoryAppliedInputTypesIllicitItemLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "illicit/violent"
    )]
    pub illicitViolent:
        Option<Vec<GenModerationCategoryAppliedInputTypesIllicitViolentItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "self-harm")]
    pub selfHarm: Option<Vec<GenModerationCategoryAppliedInputTypesSelfHarmItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "self-harm/instructions"
    )]
    pub selfHarmInstructions:
        Option<Vec<GenModerationCategoryAppliedInputTypesSelfHarmInstructionsItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "self-harm/intent"
    )]
    pub selfHarmIntent:
        Option<Vec<GenModerationCategoryAppliedInputTypesSelfHarmIntentItemLiteral>>,
    pub sexual: Vec<GenModerationCategoryAppliedInputTypesSexualItemLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "sexual/minors"
    )]
    pub sexualMinors: Option<Vec<GenModerationCategoryAppliedInputTypesSexualMinorsItemLiteral>>,
    pub violence: Vec<GenModerationCategoryAppliedInputTypesViolenceItemLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "violence/graphic"
    )]
    pub violenceGraphic:
        Option<Vec<GenModerationCategoryAppliedInputTypesViolenceGraphicItemLiteral>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModerationCategoryScores {
    pub harassment: f64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "harassment/threatening"
    )]
    pub harassmentThreatening: Option<f64>,
    pub hate: f64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "hate/threatening"
    )]
    pub hateThreatening: Option<f64>,
    pub illicit: f64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "illicit/violent"
    )]
    pub illicitViolent: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "self-harm")]
    pub selfHarm: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "self-harm/instructions"
    )]
    pub selfHarmInstructions: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "self-harm/intent"
    )]
    pub selfHarmIntent: Option<f64>,
    pub sexual: f64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "sexual/minors"
    )]
    pub sexualMinors: Option<f64>,
    pub violence: f64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "violence/graphic"
    )]
    pub violenceGraphic: Option<f64>,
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
pub struct GenOtherFileChunkingStrategyObject {
    #[serde(rename = "type")]
    pub wireType: GenOtherFileChunkingStrategyObjectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenResponsesInputTokenCountParamsText {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenResponsesInputTokenCountParamsTextVerbosityLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesInputTokenCountParamsToolChoiceSpecificProgrammaticToolCallingParam {
    #[serde(rename = "type")]
    pub wireType:
        GenResponsesInputTokenCountParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral,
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
pub struct GenResponsesResponseCompactParamsImage {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "context_compression"
    )]
    pub contextCompression: Option<GenResponsesResponseCompactParamsImageContextCompressionLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCompactParamsPromptCacheOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<GenResponsesResponseCompactParamsPromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenResponsesResponseCompactParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConversation {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseConversationParamParam {
    pub id: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsAccessPrograms {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cyber: Option<GenResponsesResponseCreateParamsAccessProgramsCyberLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsBackgroundOptions {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "completion_window"
    )]
    pub completionWindow:
        Option<GenResponsesResponseCreateParamsBackgroundOptionsCompletionWindowLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "continuation_id"
    )]
    pub continuationId: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsContextManagement {
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "compact_threshold"
    )]
    pub compactThreshold: Optional<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsImage {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "context_compression"
    )]
    pub contextCompression: Option<GenResponsesResponseCreateParamsImageContextCompressionLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsModeration {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub policy: Optional<Box<GenResponsesResponseCreateParamsModerationPolicy>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsModerationPolicy {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Box<GenResponsesResponseCreateParamsModerationPolicyInput>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenResponsesResponseCreateParamsModerationPolicyOutput>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsModerationPolicyInput {
    pub mode: GenResponsesResponseCreateParamsModerationPolicyInputModeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsModerationPolicyOutput {
    pub mode: GenResponsesResponseCreateParamsModerationPolicyOutputModeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsPromptCacheOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "comparison_response_id"
    )]
    pub comparisonResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<GenResponsesResponseCreateParamsPromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prewarm: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenResponsesResponseCreateParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsStorageRouting {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "routing_key"
    )]
    pub routingKey: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsStreamOptions {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_obfuscation"
    )]
    pub includeObfuscation: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseCreateParamsToolChoiceSpecificProgrammaticToolCallingParam {
    #[serde(rename = "type")]
    pub wireType:
        GenResponsesResponseCreateParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral,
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
pub struct GenResponsesResponseModeration {
    pub input: Value,
    pub output: Value,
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
pub struct GenResponsesResponsePromptParam {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub variables: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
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
pub struct GenResponsesResponseTextConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenResponsesResponseTextConfigParamVerbosityLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral,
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
pub struct GenResponsesToolChoiceAllowedParam {
    pub mode: GenResponsesToolChoiceAllowedParamModeLiteral,
    pub tools: Vec<BTreeMap<String, Value>>,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceAllowedParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceApplyPatch {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceApplyPatchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceApplyPatchParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceApplyPatchParamTypeLiteral,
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
pub struct GenResponsesToolChoiceCustomParam {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceCustomParamTypeLiteral,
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
pub struct GenResponsesToolChoiceFunctionParam {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceFunctionParamTypeLiteral,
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
pub struct GenResponsesToolChoiceMcpParam {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceMcpParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceShell {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceShellParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceShellParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceTypes {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceTypesTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesToolChoiceTypesParam {
    #[serde(rename = "type")]
    pub wireType: GenResponsesToolChoiceTypesParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsComparisonFilter {
    pub key: String,
    #[serde(rename = "type")]
    pub wireType: GenSharedParamsComparisonFilterTypeLiteral,
    pub value: Value,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsCompoundFilter {
    pub filters: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenSharedParamsCompoundFilterTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenSharedParamsReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<Option<GenSharedParamsReasoningEffortValueLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Box<GenSharedParamsReasoningExperimental>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "generate_summary"
    )]
    pub generateSummary: Optional<GenSharedParamsReasoningGenerateSummaryLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenSharedParamsReasoningSummaryLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsReasoningExperimental {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persistent: Option<Box<GenSharedParamsReasoningExperimentalPersistent>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsReasoningExperimentalPersistent {
    pub deadline: GenSharedParamsReasoningExperimentalPersistentDeadlineLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsResponseFormatJSONObject {
    #[serde(rename = "type")]
    pub wireType: GenSharedParamsResponseFormatJSONObjectTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsResponseFormatJSONSchema {
    #[serde(rename = "json_schema")]
    pub jsonSchema: Value,
    #[serde(rename = "type")]
    pub wireType: GenSharedParamsResponseFormatJSONSchemaTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedParamsResponseFormatText {
    #[serde(rename = "type")]
    pub wireType: GenSharedParamsResponseFormatTextTypeLiteral,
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
pub struct GenStaticFileChunkingStrategyObject {
    #[serde(rename = "static")]
    pub wireStatic: Value,
    #[serde(rename = "type")]
    pub wireType: GenStaticFileChunkingStrategyObjectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenStaticFileChunkingStrategyObjectParam {
    #[serde(rename = "static")]
    pub wireStatic: Value,
    #[serde(rename = "type")]
    pub wireType: GenStaticFileChunkingStrategyObjectParamTypeLiteral,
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
pub struct GenUploadCreateParamsExpiresAfter {
    pub anchor: GenUploadCreateParamsExpiresAfterAnchorLiteral,
    pub seconds: i64,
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
pub struct GenVectorStoreCreateParamsExpiresAfter {
    pub anchor: GenVectorStoreCreateParamsExpiresAfterAnchorLiteral,
    pub days: i64,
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
pub struct GenVectorStoreSearchParamsRankingOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ranker: Option<GenVectorStoreSearchParamsRankingOptionsRankerLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "score_threshold"
    )]
    pub scoreThreshold: Option<f64>,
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

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoreUpdateParamsExpiresAfter {
    pub anchor: GenVectorStoreUpdateParamsExpiresAfterAnchorLiteral,
    pub days: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFileBatchCreateParamsFile {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<BTreeMap<String, Value>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "chunking_strategy"
    )]
    pub chunkingStrategy: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFileContentResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFile {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_error"
    )]
    pub lastError: Optional<Box<GenVectorStoresVectorStoreFileLastError>>,
    pub object: GenVectorStoresVectorStoreFileObjectLiteral,
    pub status: GenVectorStoresVectorStoreFileStatusLiteral,
    #[serde(rename = "usage_bytes")]
    pub usageBytes: i64,
    #[serde(rename = "vector_store_id")]
    pub vectorStoreId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<BTreeMap<String, GenVectorStoresVectorStoreFileAttributesEntryUnion>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "chunking_strategy"
    )]
    pub chunkingStrategy: Optional<GenVectorStoresVectorStoreFileChunkingStrategyUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFileBatch {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "file_counts")]
    pub fileCounts: Box<GenVectorStoresVectorStoreFileBatchFileCounts>,
    pub object: GenVectorStoresVectorStoreFileBatchObjectLiteral,
    pub status: GenVectorStoresVectorStoreFileBatchStatusLiteral,
    #[serde(rename = "vector_store_id")]
    pub vectorStoreId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFileBatchFileCounts {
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
pub struct GenVectorStoresVectorStoreFileDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenVectorStoresVectorStoreFileDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFileLastError {
    pub code: GenVectorStoresVectorStoreFileLastErrorCodeLiteral,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoiceConsentsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoiceConsentsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoiceConsentsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoiceConsentsUpdateRequest {
    pub name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAudioVoicesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchesCancelRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchesCreateRequest {
    #[serde(rename = "completion_window")]
    pub completionWindow: GenBatchesCreateRequestCompletionWindowLiteral,
    pub endpoint: GenBatchesCreateRequestEndpointLiteral,
    #[serde(rename = "input_file_id")]
    pub inputFileId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "output_expires_after"
    )]
    pub outputExpiresAfter: Option<Box<GenBatchCreateParamsOutputExpiresAfter>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBatchesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionsCreateRequest {
    pub model: GenChatCompletionsCreateRequestModelUnion,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenChatCompletionsCreateRequestServiceTierLiteral>,
    pub messages: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenChatChatCompletionAudioParam>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frequency_penalty"
    )]
    pub frequencyPenalty: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "function_call"
    )]
    pub functionCall: Option<GenChatCompletionsCreateRequestFunctionCallUnion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub functions: Option<Vec<Box<GenChatCompletionCreateParamsFunction>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "logit_bias"
    )]
    pub logitBias: Optional<BTreeMap<String, i64>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_completion_tokens"
    )]
    pub maxCompletionTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_tokens"
    )]
    pub maxTokens: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub modalities: Optional<Vec<GenChatCompletionsCreateRequestModalitiesItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<Box<GenChatCompletionCreateParamsModeration>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub n: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Option<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prediction: Optional<Box<GenChatChatCompletionPredictionContentParam>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "presence_penalty"
    )]
    pub presencePenalty: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_key"
    )]
    pub promptCacheKey: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions: Option<Box<GenChatCompletionCreateParamsPromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention: Optional<GenChatCompletionsCreateRequestPromptCacheRetentionLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort:
        Optional<Option<GenChatCompletionsCreateRequestReasoningEffortValueLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "response_format"
    )]
    pub responseFormat: Option<GenChatCompletionsCreateRequestResponseFormatUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub seed: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stop: Optional<GenChatCompletionsCreateRequestStopUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_options"
    )]
    pub streamOptions: Optional<Box<GenChatChatCompletionStreamOptionsParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "tool_choice"
    )]
    pub toolChoice: Option<GenChatCompletionsCreateRequestToolChoiceUnion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "top_logprobs"
    )]
    pub topLogprobs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenChatCompletionsCreateRequestVerbosityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "web_search_options"
    )]
    pub webSearchOptions: Option<Box<GenChatCompletionCreateParamsWebSearchOptions>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenChatCompletionsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionsMessagesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenChatCompletionsMessagesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatCompletionsUpdateRequest {
    pub metadata: RequiredNullable<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFilesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFilesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenFilesListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFilesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGradersRunRequest {
    pub grader: GenFineTuningAlphaGradersRunRequestGraderUnion,
    #[serde(rename = "model_sample")]
    pub modelSample: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGradersValidateRequest {
    pub grader: GenFineTuningAlphaGradersValidateRequestGraderUnion,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionsCreateRequest {
    #[serde(rename = "project_ids")]
    pub projectIds: Vec<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenFineTuningCheckpointsPermissionsListRequestOrderLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_id"
    )]
    pub projectId: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionsRetrieveRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenFineTuningCheckpointsPermissionsRetrieveRequestOrderLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_id"
    )]
    pub projectId: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsCancelRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsCheckpointsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsCreateRequest {
    pub model: String,
    #[serde(rename = "training_file")]
    pub trainingFile: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<Box<GenFineTuningJobCreateParamsHyperparameters>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub integrations: Optional<Vec<Box<GenFineTuningJobCreateParamsIntegration>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<Box<GenFineTuningJobCreateParamsMethod>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub seed: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub suffix: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "validation_file"
    )]
    pub validationFile: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsListEventsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsPauseRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsResumeRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenImagesGenerateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<GenImagesGenerateRequestModelUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    pub prompt: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<GenImagesGenerateRequestBackgroundLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<GenImagesGenerateRequestComplexityLiteral>,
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
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<GenImagesGenerateRequestModerationLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub n: Optional<i64>,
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
    pub outputFormat: Optional<GenImagesGenerateRequestOutputFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<GenImagesGenerateRequestQualityLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<GenImagesGenerateRequestResponseFormatLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub style: Optional<GenImagesGenerateRequestStyleLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<Box<GenImageGenerateParamsSvg>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModelsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModelsListRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModelsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenModerationsCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<GenModerationsCreateRequestModelUnion>,
    pub input: GenModerationsCreateRequestInputUnion,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesCancelRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesCompactRequest {
    pub model: RequiredNullable<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenResponsesCompactRequestServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Box<GenResponsesResponseCompactParamsImage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<GenResponsesCompactRequestInputUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_response_id"
    )]
    pub previousResponseId: Optional<String>,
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
    pub promptCacheOptions: Optional<Box<GenResponsesResponseCompactParamsPromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention: Optional<GenResponsesCompactRequestPromptCacheRetentionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenSharedParamsReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<Option<GenResponsesCreateRequestServiceTierValueLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "access_programs"
    )]
    pub accessPrograms: Option<Box<GenResponsesResponseCreateParamsAccessPrograms>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "background_options"
    )]
    pub backgroundOptions: Option<Box<GenResponsesResponseCreateParamsBackgroundOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "context_management"
    )]
    pub contextManagement: Optional<Vec<Box<GenResponsesResponseCreateParamsContextManagement>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<GenResponsesCreateRequestConversationUnion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Box<GenResponsesResponseCreateParamsImage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include: Optional<Vec<GenResponsesCreateRequestIncludeItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<GenResponsesCreateRequestInputUnion>,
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
    pub moderation: Optional<Box<GenResponsesResponseCreateParamsModeration>>,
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
    pub prompt: Optional<Box<GenResponsesResponsePromptParam>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_key"
    )]
    pub promptCacheKey: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions: Option<Box<GenResponsesResponseCreateParamsPromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention: Optional<GenResponsesCreateRequestPromptCacheRetentionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenSharedParamsReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "storage_routing"
    )]
    pub storageRouting: Optional<Box<GenResponsesResponseCreateParamsStorageRouting>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_options"
    )]
    pub streamOptions: Optional<Box<GenResponsesResponseCreateParamsStreamOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<Box<GenResponsesResponseTextConfigParam>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "tool_choice"
    )]
    pub toolChoice: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "top_logprobs"
    )]
    pub topLogprobs: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub truncation: Optional<GenResponsesCreateRequestTruncationLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesInputItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<GenResponsesInputItemsListRequestIncludeItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenResponsesInputItemsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesInputTokensCountRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<GenResponsesInputTokensCountRequestConversationUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<GenResponsesInputTokensCountRequestInputUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Optional<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub personality: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "previous_response_id"
    )]
    pub previousResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenSharedParamsReasoning>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenResponsesInputTokenCountParamsText>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncation: Option<GenResponsesInputTokensCountRequestTruncationLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenResponsesRetrieveRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<GenResponsesRetrieveRequestIncludeItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_obfuscation"
    )]
    pub includeObfuscation: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "starting_after"
    )]
    pub startingAfter: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenUploadsCancelRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenUploadsCompleteRequest {
    #[serde(rename = "part_ids")]
    pub partIds: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub md5: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenUploadsCreateRequest {
    pub bytes: i64,
    pub filename: String,
    #[serde(rename = "mime_type")]
    pub mimeType: String,
    pub purpose: GenUploadsCreateRequestPurposeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_after"
    )]
    pub expiresAfter: Option<Box<GenUploadCreateParamsExpiresAfter>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresCreateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "chunking_strategy"
    )]
    pub chunkingStrategy: Option<GenVectorStoresCreateRequestChunkingStrategyUnion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_after"
    )]
    pub expiresAfter: Option<Box<GenVectorStoreCreateParamsExpiresAfter>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFileBatchesCancelRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFileBatchesCreateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes:
        Optional<BTreeMap<String, GenVectorStoresFileBatchesCreateRequestAttributesEntryUnion>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "chunking_strategy"
    )]
    pub chunkingStrategy: Option<GenVectorStoresFileBatchesCreateRequestChunkingStrategyUnion>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<Box<GenVectorStoresFileBatchCreateParamsFile>>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFileBatchesListFilesRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<GenVectorStoresFileBatchesListFilesRequestFilterLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenVectorStoresFileBatchesListFilesRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFileBatchesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFilesContentRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFilesCreateRequest {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes:
        Optional<BTreeMap<String, GenVectorStoresFilesCreateRequestAttributesEntryUnion>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "chunking_strategy"
    )]
    pub chunkingStrategy: Option<GenVectorStoresFilesCreateRequestChunkingStrategyUnion>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFilesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFilesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<GenVectorStoresFilesListRequestFilterLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenVectorStoresFilesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFilesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFilesUpdateRequest {
    pub attributes:
        RequiredNullable<BTreeMap<String, GenVectorStoresFilesUpdateRequestAttributesEntryUnion>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenVectorStoresListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresSearchRequest {
    pub query: GenVectorStoresSearchRequestQueryUnion,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<GenVectorStoresSearchRequestFiltersUnion>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_num_results"
    )]
    pub maxNumResults: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "ranking_options"
    )]
    pub rankingOptions: Option<Box<GenVectorStoreSearchParamsRankingOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "rewrite_query"
    )]
    pub rewriteQuery: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenVectorStoreUpdateParamsExpiresAfter>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
}

pub struct GenAudioResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenAudioVoiceConsentsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenAudioVoicesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBatchesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenChatResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenChatCompletionsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenChatCompletionsMessagesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFilesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFineTuningResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFineTuningAlphaResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFineTuningAlphaGradersResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFineTuningCheckpointsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFineTuningCheckpointsPermissionsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFineTuningJobsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenFineTuningJobsCheckpointsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenImagesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenModelsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenModerationsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenResponsesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenResponsesInputItemsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenResponsesInputTokensResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenUploadsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenVectorStoresResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenVectorStoresFileBatchesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenVectorStoresFilesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct StrictStable<'a> {
    client: &'a Client,
}
impl Client {
    pub fn StrictStable(&self) -> StrictStable<'_> {
        StrictStable { client: self }
    }
}
impl StrictStable<'_> {
    pub fn Audio(&self) -> GenAudioResource<'_> {
        GenAudioResource {
            client: self.client,
        }
    }
    pub fn Batches(&self) -> GenBatchesResource<'_> {
        GenBatchesResource {
            client: self.client,
        }
    }
    pub fn Chat(&self) -> GenChatResource<'_> {
        GenChatResource {
            client: self.client,
        }
    }
    pub fn Files(&self) -> GenFilesResource<'_> {
        GenFilesResource {
            client: self.client,
        }
    }
    pub fn FineTuning(&self) -> GenFineTuningResource<'_> {
        GenFineTuningResource {
            client: self.client,
        }
    }
    pub fn Images(&self) -> GenImagesResource<'_> {
        GenImagesResource {
            client: self.client,
        }
    }
    pub fn Models(&self) -> GenModelsResource<'_> {
        GenModelsResource {
            client: self.client,
        }
    }
    pub fn Moderations(&self) -> GenModerationsResource<'_> {
        GenModerationsResource {
            client: self.client,
        }
    }
    pub fn Responses(&self) -> GenResponsesResource<'_> {
        GenResponsesResource {
            client: self.client,
        }
    }
    pub fn Uploads(&self) -> GenUploadsResource<'_> {
        GenUploadsResource {
            client: self.client,
        }
    }
    pub fn VectorStores(&self) -> GenVectorStoresResource<'_> {
        GenVectorStoresResource {
            client: self.client,
        }
    }
}

impl<'a> GenAudioResource<'a> {
    pub fn VoiceConsents(&self) -> GenAudioVoiceConsentsResource<'a> {
        GenAudioVoiceConsentsResource {
            client: self.client,
        }
    }
    pub fn Voices(&self) -> GenAudioVoicesResource<'a> {
        GenAudioVoicesResource {
            client: self.client,
        }
    }
}

impl<'a> GenAudioVoiceConsentsResource<'a> {
    pub fn PrepareDelete(
        &self,
        consentId: &str,
    ) -> Result<IndexedRequest<GenAudioVoiceConsentDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/audio/voice_consents/{consent_id}",
                pathArgs: &[("consent_id", consentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(&self, consentId: &str) -> Result<GenAudioVoiceConsentDeleted, Error> {
        self.PrepareDelete(consentId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAudioVoiceConsentsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAudioVoiceConsent, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/audio/voice_consents",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(
        &self,
        params: &GenAudioVoiceConsentsListRequest,
    ) -> Result<IndexedPage<GenAudioVoiceConsent, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        consentId: &str,
    ) -> Result<IndexedRequest<GenAudioVoiceConsent>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/audio/voice_consents/{consent_id}",
                pathArgs: &[("consent_id", consentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, consentId: &str) -> Result<GenAudioVoiceConsent, Error> {
        self.PrepareRetrieve(consentId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        consentId: &str,
        params: &GenAudioVoiceConsentsUpdateRequest,
    ) -> Result<IndexedRequest<GenAudioVoiceConsent>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/audio/voice_consents/{consent_id}",
                pathArgs: &[("consent_id", consentId)],
                fixedQuery: &[],
                bodyKeys: &["name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Update(
        &self,
        consentId: &str,
        params: &GenAudioVoiceConsentsUpdateRequest,
    ) -> Result<GenAudioVoiceConsent, Error> {
        self.PrepareUpdate(consentId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAudioVoicesResource<'a> {
    pub fn PrepareDelete(
        &self,
        voiceId: &str,
    ) -> Result<IndexedRequest<GenAudioVoiceDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/audio/voices/{voice_id}",
                pathArgs: &[("voice_id", voiceId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(&self, voiceId: &str) -> Result<GenAudioVoiceDeleted, Error> {
        self.PrepareDelete(voiceId)?.Send(self.client).await
    }
}

impl<'a> GenBatchesResource<'a> {
    pub fn PrepareCancel(&self, batchId: &str) -> Result<IndexedRequest<GenBatch>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/batches/{batch_id}/cancel",
                pathArgs: &[("batch_id", batchId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Cancel(&self, batchId: &str) -> Result<GenBatch, Error> {
        self.PrepareCancel(batchId)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBatchesCreateRequest,
    ) -> Result<IndexedRequest<GenBatch>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/batches",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "completion_window",
                    "endpoint",
                    "input_file_id",
                    "metadata",
                    "output_expires_after",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(&self, params: &GenBatchesCreateRequest) -> Result<GenBatch, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBatchesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBatch, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/batches",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(
        &self,
        params: &GenBatchesListRequest,
    ) -> Result<IndexedPage<GenBatch, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(&self, batchId: &str) -> Result<IndexedRequest<GenBatch>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/batches/{batch_id}",
                pathArgs: &[("batch_id", batchId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, batchId: &str) -> Result<GenBatch, Error> {
        self.PrepareRetrieve(batchId)?.Send(self.client).await
    }
}

impl<'a> GenChatResource<'a> {
    pub fn Completions(&self) -> GenChatCompletionsResource<'a> {
        GenChatCompletionsResource {
            client: self.client,
        }
    }
}

impl<'a> GenChatCompletionsResource<'a> {
    pub fn Messages(&self) -> GenChatCompletionsMessagesResource<'a> {
        GenChatCompletionsMessagesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenChatCompletionsCreateRequest,
    ) -> Result<IndexedRequest<GenChatChatCompletion>, Error> {
        let values = serde_json::to_value(params)?;
        if values.get("stream").and_then(Value::as_bool) == Some(true) {
            return Err(Error::InvalidRequest("Use the streaming operation".into()));
        }
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/chat/completions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "service_tier",
                    "messages",
                    "audio",
                    "frequency_penalty",
                    "function_call",
                    "functions",
                    "logit_bias",
                    "logprobs",
                    "max_completion_tokens",
                    "max_tokens",
                    "metadata",
                    "modalities",
                    "moderation",
                    "n",
                    "parallel_tool_calls",
                    "prediction",
                    "presence_penalty",
                    "prompt_cache_key",
                    "prompt_cache_options",
                    "prompt_cache_retention",
                    "reasoning_effort",
                    "response_format",
                    "safety_identifier",
                    "seed",
                    "stop",
                    "store",
                    "stream_options",
                    "temperature",
                    "tool_choice",
                    "tools",
                    "top_logprobs",
                    "top_p",
                    "user",
                    "verbosity",
                    "web_search_options",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenChatCompletionsCreateRequest,
    ) -> Result<GenChatChatCompletion, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub async fn CreateStream(
        &self,
        params: &GenChatCompletionsCreateRequest,
    ) -> Result<SseStream, Error> {
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenChatChatCompletion>(
            IndexedRoute {
                method: Method::POST,
                path: "/chat/completions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "service_tier",
                    "messages",
                    "audio",
                    "frequency_penalty",
                    "function_call",
                    "functions",
                    "logit_bias",
                    "logprobs",
                    "max_completion_tokens",
                    "max_tokens",
                    "metadata",
                    "modalities",
                    "moderation",
                    "n",
                    "parallel_tool_calls",
                    "prediction",
                    "presence_penalty",
                    "prompt_cache_key",
                    "prompt_cache_options",
                    "prompt_cache_retention",
                    "reasoning_effort",
                    "response_format",
                    "safety_identifier",
                    "seed",
                    "stop",
                    "store",
                    "stream_options",
                    "temperature",
                    "tool_choice",
                    "tools",
                    "top_logprobs",
                    "top_p",
                    "user",
                    "verbosity",
                    "web_search_options",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )?
        .OpenEvents(self.client)
        .await
    }
    pub fn PrepareDelete(
        &self,
        completionId: &str,
    ) -> Result<IndexedRequest<GenChatChatCompletionDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/chat/completions/{completion_id}",
                pathArgs: &[("completion_id", completionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(&self, completionId: &str) -> Result<GenChatChatCompletionDeleted, Error> {
        self.PrepareDelete(completionId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenChatCompletionsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenChatChatCompletion, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/chat/completions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "metadata", "model", "order"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(
        &self,
        params: &GenChatCompletionsListRequest,
    ) -> Result<IndexedPage<GenChatChatCompletion, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        completionId: &str,
    ) -> Result<IndexedRequest<GenChatChatCompletion>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/chat/completions/{completion_id}",
                pathArgs: &[("completion_id", completionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, completionId: &str) -> Result<GenChatChatCompletion, Error> {
        self.PrepareRetrieve(completionId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        completionId: &str,
        params: &GenChatCompletionsUpdateRequest,
    ) -> Result<IndexedRequest<GenChatChatCompletion>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/chat/completions/{completion_id}",
                pathArgs: &[("completion_id", completionId)],
                fixedQuery: &[],
                bodyKeys: &["metadata"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Update(
        &self,
        completionId: &str,
        params: &GenChatCompletionsUpdateRequest,
    ) -> Result<GenChatChatCompletion, Error> {
        self.PrepareUpdate(completionId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenChatCompletionsMessagesResource<'a> {
    pub fn PrepareList(
        &self,
        completionId: &str,
        params: &GenChatCompletionsMessagesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenChatChatCompletionStoreMessage, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/chat/completions/{completion_id}/messages",
                pathArgs: &[("completion_id", completionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(
        &self,
        completionId: &str,
        params: &GenChatCompletionsMessagesListRequest,
    ) -> Result<IndexedPage<GenChatChatCompletionStoreMessage, false>, Error> {
        self.PrepareList(completionId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenFilesResource<'a> {
    pub fn PrepareDelete(&self, fileId: &str) -> Result<IndexedRequest<GenFileDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/files/{file_id}",
                pathArgs: &[("file_id", fileId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(&self, fileId: &str) -> Result<GenFileDeleted, Error> {
        self.PrepareDelete(fileId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenFilesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenFileObject, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/files",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order", "purpose"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(
        &self,
        params: &GenFilesListRequest,
    ) -> Result<IndexedPage<GenFileObject, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(&self, fileId: &str) -> Result<IndexedRequest<GenFileObject>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/files/{file_id}",
                pathArgs: &[("file_id", fileId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, fileId: &str) -> Result<GenFileObject, Error> {
        self.PrepareRetrieve(fileId)?.Send(self.client).await
    }
}

impl<'a> GenFineTuningResource<'a> {
    pub fn Alpha(&self) -> GenFineTuningAlphaResource<'a> {
        GenFineTuningAlphaResource {
            client: self.client,
        }
    }
    pub fn Checkpoints(&self) -> GenFineTuningCheckpointsResource<'a> {
        GenFineTuningCheckpointsResource {
            client: self.client,
        }
    }
    pub fn Jobs(&self) -> GenFineTuningJobsResource<'a> {
        GenFineTuningJobsResource {
            client: self.client,
        }
    }
}

impl<'a> GenFineTuningAlphaResource<'a> {
    pub fn Graders(&self) -> GenFineTuningAlphaGradersResource<'a> {
        GenFineTuningAlphaGradersResource {
            client: self.client,
        }
    }
}

impl<'a> GenFineTuningAlphaGradersResource<'a> {
    pub fn PrepareRun(
        &self,
        params: &GenFineTuningAlphaGradersRunRequest,
    ) -> Result<IndexedRequest<GenFineTuningAlphaGraderRunResponse>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.alpha.graders.run", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/fine_tuning/alpha/graders/run",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &["grader", "model_sample", "item"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Run(
        &self,
        params: &GenFineTuningAlphaGradersRunRequest,
    ) -> Result<GenFineTuningAlphaGraderRunResponse, Error> {
        self.PrepareRun(params)?.Send(self.client).await
    }
    pub fn PrepareValidate(
        &self,
        params: &GenFineTuningAlphaGradersValidateRequest,
    ) -> Result<IndexedRequest<GenFineTuningAlphaGraderValidateResponse>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.alpha.graders.validate", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/fine_tuning/alpha/graders/validate",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &["grader"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Validate(
        &self,
        params: &GenFineTuningAlphaGradersValidateRequest,
    ) -> Result<GenFineTuningAlphaGraderValidateResponse, Error> {
        self.PrepareValidate(params)?.Send(self.client).await
    }
}

impl<'a> GenFineTuningCheckpointsResource<'a> {
    pub fn Permissions(&self) -> GenFineTuningCheckpointsPermissionsResource<'a> {
        GenFineTuningCheckpointsPermissionsResource {
            client: self.client,
        }
    }
}

impl<'a> GenFineTuningCheckpointsPermissionsResource<'a> {
    pub fn PrepareCreate(
        &self,
        fineTunedModelCheckpoint: &str,
        params: &GenFineTuningCheckpointsPermissionsCreateRequest,
    ) -> Result<IndexedRequest<IndexedList<GenFineTuningCheckpointsPermissionCreateResponse>>, Error>
    {
        self.client
            .PrepareDeprecated("client.fine_tuning.checkpoints.permissions.create", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions",
                        pathArgs: &[("fine_tuned_model_checkpoint", fineTunedModelCheckpoint)],
                        fixedQuery: &[],
                        bodyKeys: &["project_ids"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Create(
        &self,
        fineTunedModelCheckpoint: &str,
        params: &GenFineTuningCheckpointsPermissionsCreateRequest,
    ) -> Result<IndexedList<GenFineTuningCheckpointsPermissionCreateResponse>, Error> {
        self.PrepareCreate(fineTunedModelCheckpoint, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        fineTunedModelCheckpoint: &str,
        permissionId: &str,
    ) -> Result<IndexedRequest<GenFineTuningCheckpointsPermissionDeleteResponse>, Error> {
        self.client.PrepareDeprecated("client.fine_tuning.checkpoints.permissions.delete", || {
        let values=serde_json::json!({});
        PrepareIndexed(IndexedRoute {method:Method::DELETE,path:"/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions/{permission_id}",pathArgs:&[("fine_tuned_model_checkpoint",fineTunedModelCheckpoint), ("permission_id",permissionId)],fixedQuery:&[],bodyKeys:&[],queryKeys:&[],betaKey:None},values)
        })
    }
    pub async fn Delete(
        &self,
        fineTunedModelCheckpoint: &str,
        permissionId: &str,
    ) -> Result<GenFineTuningCheckpointsPermissionDeleteResponse, Error> {
        self.PrepareDelete(fineTunedModelCheckpoint, permissionId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        fineTunedModelCheckpoint: &str,
        params: &GenFineTuningCheckpointsPermissionsListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenFineTuningCheckpointsPermissionListResponse, true>>,
        Error,
    > {
        self.client
            .PrepareDeprecated("client.fine_tuning.checkpoints.permissions.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions",
                        pathArgs: &[("fine_tuned_model_checkpoint", fineTunedModelCheckpoint)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "limit", "order", "project_id"],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn List(
        &self,
        fineTunedModelCheckpoint: &str,
        params: &GenFineTuningCheckpointsPermissionsListRequest,
    ) -> Result<IndexedPage<GenFineTuningCheckpointsPermissionListResponse, true>, Error> {
        self.PrepareList(fineTunedModelCheckpoint, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        fineTunedModelCheckpoint: &str,
        params: &GenFineTuningCheckpointsPermissionsRetrieveRequest,
    ) -> Result<IndexedRequest<GenFineTuningCheckpointsPermissionRetrieveResponse>, Error> {
        self.client.PrepareDeprecated(
            "client.fine_tuning.checkpoints.permissions.retrieve",
            || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/fine_tuning/checkpoints/{fine_tuned_model_checkpoint}/permissions",
                        pathArgs: &[("fine_tuned_model_checkpoint", fineTunedModelCheckpoint)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "limit", "order", "project_id"],
                        betaKey: None,
                    },
                    values,
                )
            },
        )
    }
    pub async fn Retrieve(
        &self,
        fineTunedModelCheckpoint: &str,
        params: &GenFineTuningCheckpointsPermissionsRetrieveRequest,
    ) -> Result<GenFineTuningCheckpointsPermissionRetrieveResponse, Error> {
        self.PrepareRetrieve(fineTunedModelCheckpoint, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenFineTuningJobsResource<'a> {
    pub fn Checkpoints(&self) -> GenFineTuningJobsCheckpointsResource<'a> {
        GenFineTuningJobsCheckpointsResource {
            client: self.client,
        }
    }
    pub fn PrepareCancel(
        &self,
        fineTuningJobId: &str,
    ) -> Result<IndexedRequest<GenFineTuningFineTuningJob>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.cancel", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/fine_tuning/jobs/{fine_tuning_job_id}/cancel",
                        pathArgs: &[("fine_tuning_job_id", fineTuningJobId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Cancel(&self, fineTuningJobId: &str) -> Result<GenFineTuningFineTuningJob, Error> {
        self.PrepareCancel(fineTuningJobId)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenFineTuningJobsCreateRequest,
    ) -> Result<IndexedRequest<GenFineTuningFineTuningJob>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.create", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/fine_tuning/jobs",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &[
                            "model",
                            "training_file",
                            "hyperparameters",
                            "integrations",
                            "metadata",
                            "method",
                            "seed",
                            "suffix",
                            "validation_file",
                        ],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Create(
        &self,
        params: &GenFineTuningJobsCreateRequest,
    ) -> Result<GenFineTuningFineTuningJob, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenFineTuningJobsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenFineTuningFineTuningJob, false>>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/fine_tuning/jobs",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "limit", "metadata"],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn List(
        &self,
        params: &GenFineTuningJobsListRequest,
    ) -> Result<IndexedPage<GenFineTuningFineTuningJob, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareListEvents(
        &self,
        fineTuningJobId: &str,
        params: &GenFineTuningJobsListEventsRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenFineTuningFineTuningJobEvent, false>>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.list_events", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/fine_tuning/jobs/{fine_tuning_job_id}/events",
                        pathArgs: &[("fine_tuning_job_id", fineTuningJobId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "limit"],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn ListEvents(
        &self,
        fineTuningJobId: &str,
        params: &GenFineTuningJobsListEventsRequest,
    ) -> Result<IndexedPage<GenFineTuningFineTuningJobEvent, false>, Error> {
        self.PrepareListEvents(fineTuningJobId, params)?
            .Send(self.client)
            .await
    }
    pub fn PreparePause(
        &self,
        fineTuningJobId: &str,
    ) -> Result<IndexedRequest<GenFineTuningFineTuningJob>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.pause", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/fine_tuning/jobs/{fine_tuning_job_id}/pause",
                        pathArgs: &[("fine_tuning_job_id", fineTuningJobId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Pause(&self, fineTuningJobId: &str) -> Result<GenFineTuningFineTuningJob, Error> {
        self.PreparePause(fineTuningJobId)?.Send(self.client).await
    }
    pub fn PrepareResume(
        &self,
        fineTuningJobId: &str,
    ) -> Result<IndexedRequest<GenFineTuningFineTuningJob>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.resume", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/fine_tuning/jobs/{fine_tuning_job_id}/resume",
                        pathArgs: &[("fine_tuning_job_id", fineTuningJobId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Resume(&self, fineTuningJobId: &str) -> Result<GenFineTuningFineTuningJob, Error> {
        self.PrepareResume(fineTuningJobId)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        fineTuningJobId: &str,
    ) -> Result<IndexedRequest<GenFineTuningFineTuningJob>, Error> {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.retrieve", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/fine_tuning/jobs/{fine_tuning_job_id}",
                        pathArgs: &[("fine_tuning_job_id", fineTuningJobId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Retrieve(
        &self,
        fineTuningJobId: &str,
    ) -> Result<GenFineTuningFineTuningJob, Error> {
        self.PrepareRetrieve(fineTuningJobId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenFineTuningJobsCheckpointsResource<'a> {
    pub fn PrepareList(
        &self,
        fineTuningJobId: &str,
        params: &GenFineTuningJobsCheckpointsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenFineTuningJobsFineTuningJobCheckpoint, false>>, Error>
    {
        self.client
            .PrepareDeprecated("client.fine_tuning.jobs.checkpoints.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/fine_tuning/jobs/{fine_tuning_job_id}/checkpoints",
                        pathArgs: &[("fine_tuning_job_id", fineTuningJobId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "limit"],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn List(
        &self,
        fineTuningJobId: &str,
        params: &GenFineTuningJobsCheckpointsListRequest,
    ) -> Result<IndexedPage<GenFineTuningJobsFineTuningJobCheckpoint, false>, Error> {
        self.PrepareList(fineTuningJobId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenImagesResource<'a> {
    pub fn PrepareGenerate(
        &self,
        params: &GenImagesGenerateRequest,
    ) -> Result<IndexedRequest<GenImagesResponse>, Error> {
        let values = serde_json::to_value(params)?;
        if values.get("stream").and_then(Value::as_bool) == Some(true) {
            return Err(Error::InvalidRequest("Use the streaming operation".into()));
        }
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/images/generations",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "prompt",
                    "background",
                    "complexity",
                    "frame_count",
                    "frame_duration_ms",
                    "moderation",
                    "n",
                    "output_compression",
                    "output_format",
                    "partial_images",
                    "quality",
                    "response_format",
                    "safety_identifier",
                    "size",
                    "style",
                    "svg",
                    "user",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Generate(
        &self,
        params: &GenImagesGenerateRequest,
    ) -> Result<GenImagesResponse, Error> {
        self.PrepareGenerate(params)?.Send(self.client).await
    }
    pub async fn GenerateStream(
        &self,
        params: &GenImagesGenerateRequest,
    ) -> Result<SseStream, Error> {
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenImagesResponse>(
            IndexedRoute {
                method: Method::POST,
                path: "/images/generations",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "prompt",
                    "background",
                    "complexity",
                    "frame_count",
                    "frame_duration_ms",
                    "moderation",
                    "n",
                    "output_compression",
                    "output_format",
                    "partial_images",
                    "quality",
                    "response_format",
                    "safety_identifier",
                    "size",
                    "style",
                    "svg",
                    "user",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )?
        .OpenEvents(self.client)
        .await
    }
}

impl<'a> GenModelsResource<'a> {
    pub fn PrepareDelete(&self, model: &str) -> Result<IndexedRequest<GenModelDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/models/{model}",
                pathArgs: &[("model", model)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(&self, model: &str) -> Result<GenModelDeleted, Error> {
        self.PrepareDelete(model)?.Send(self.client).await
    }
    pub fn PrepareList(&self) -> Result<IndexedRequest<IndexedList<GenModel>>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/models",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(&self) -> Result<IndexedList<GenModel>, Error> {
        self.PrepareList()?.Send(self.client).await
    }
    pub fn PrepareRetrieve(&self, model: &str) -> Result<IndexedRequest<GenModel>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/models/{model}",
                pathArgs: &[("model", model)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, model: &str) -> Result<GenModel, Error> {
        self.PrepareRetrieve(model)?.Send(self.client).await
    }
}

impl<'a> GenModerationsResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenModerationsCreateRequest,
    ) -> Result<IndexedRequest<GenModerationCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/moderations",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["model", "input"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenModerationsCreateRequest,
    ) -> Result<GenModerationCreateResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
}

impl<'a> GenResponsesResource<'a> {
    pub fn InputItems(&self) -> GenResponsesInputItemsResource<'a> {
        GenResponsesInputItemsResource {
            client: self.client,
        }
    }
    pub fn InputTokens(&self) -> GenResponsesInputTokensResource<'a> {
        GenResponsesInputTokensResource {
            client: self.client,
        }
    }
    pub fn PrepareCancel(
        &self,
        responseId: &str,
    ) -> Result<IndexedRequest<GenResponsesResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses/{response_id}/cancel",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Cancel(&self, responseId: &str) -> Result<GenResponsesResponse, Error> {
        self.PrepareCancel(responseId)?.Send(self.client).await
    }
    pub fn PrepareCompact(
        &self,
        params: &GenResponsesCompactRequest,
    ) -> Result<IndexedRequest<GenResponsesCompactedResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses/compact",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "service_tier",
                    "image",
                    "input",
                    "instructions",
                    "previous_response_id",
                    "prompt_cache_key",
                    "prompt_cache_options",
                    "prompt_cache_retention",
                    "reasoning",
                    "safety_identifier",
                    "tools",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Compact(
        &self,
        params: &GenResponsesCompactRequest,
    ) -> Result<GenResponsesCompactedResponse, Error> {
        self.PrepareCompact(params)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenResponsesCreateRequest,
    ) -> Result<IndexedRequest<GenResponsesResponse>, Error> {
        let values = serde_json::to_value(params)?;
        if values.get("stream").and_then(Value::as_bool) == Some(true) {
            return Err(Error::InvalidRequest("Use the streaming operation".into()));
        }
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "service_tier",
                    "access_programs",
                    "background",
                    "background_options",
                    "context_management",
                    "conversation",
                    "image",
                    "include",
                    "input",
                    "instructions",
                    "max_output_tokens",
                    "max_tool_calls",
                    "metadata",
                    "moderation",
                    "parallel_tool_calls",
                    "previous_response_id",
                    "prompt",
                    "prompt_cache_key",
                    "prompt_cache_options",
                    "prompt_cache_retention",
                    "reasoning",
                    "safety_identifier",
                    "storage_routing",
                    "store",
                    "stream_options",
                    "temperature",
                    "text",
                    "tool_choice",
                    "tools",
                    "top_logprobs",
                    "top_p",
                    "truncation",
                    "user",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenResponsesCreateRequest,
    ) -> Result<GenResponsesResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub async fn CreateStream(
        &self,
        params: &GenResponsesCreateRequest,
    ) -> Result<SseStream, Error> {
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenResponsesResponse>(
            IndexedRoute {
                method: Method::POST,
                path: "/responses",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "service_tier",
                    "access_programs",
                    "background",
                    "background_options",
                    "context_management",
                    "conversation",
                    "image",
                    "include",
                    "input",
                    "instructions",
                    "max_output_tokens",
                    "max_tool_calls",
                    "metadata",
                    "moderation",
                    "parallel_tool_calls",
                    "previous_response_id",
                    "prompt",
                    "prompt_cache_key",
                    "prompt_cache_options",
                    "prompt_cache_retention",
                    "reasoning",
                    "safety_identifier",
                    "storage_routing",
                    "store",
                    "stream_options",
                    "temperature",
                    "text",
                    "tool_choice",
                    "tools",
                    "top_logprobs",
                    "top_p",
                    "truncation",
                    "user",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )?
        .OpenEvents(self.client)
        .await
    }
    pub fn PrepareDelete(&self, responseId: &str) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/responses/{response_id}",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Delete(&self, responseId: &str) -> Result<(), Error> {
        self.PrepareDelete(responseId)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        responseId: &str,
        params: &GenResponsesRetrieveRequest,
    ) -> Result<IndexedRequest<GenResponsesResponse>, Error> {
        let values = serde_json::to_value(params)?;
        if values.get("stream").and_then(Value::as_bool) == Some(true) {
            return Err(Error::InvalidRequest("Use the streaming operation".into()));
        }
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/responses/{response_id}",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["include", "include_obfuscation", "starting_after", "stream"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(
        &self,
        responseId: &str,
        params: &GenResponsesRetrieveRequest,
    ) -> Result<GenResponsesResponse, Error> {
        self.PrepareRetrieve(responseId, params)?
            .Send(self.client)
            .await
    }
    pub async fn RetrieveStream(
        &self,
        responseId: &str,
        params: &GenResponsesRetrieveRequest,
    ) -> Result<SseStream, Error> {
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenResponsesResponse>(
            IndexedRoute {
                method: Method::GET,
                path: "/responses/{response_id}",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["include", "include_obfuscation", "starting_after", "stream"],
                betaKey: None,
            },
            values,
        )?
        .OpenEvents(self.client)
        .await
    }
}

impl<'a> GenResponsesInputItemsResource<'a> {
    pub fn PrepareList(
        &self,
        responseId: &str,
        params: &GenResponsesInputItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<Value, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/responses/{response_id}/input_items",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "include", "limit", "order"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(
        &self,
        responseId: &str,
        params: &GenResponsesInputItemsListRequest,
    ) -> Result<IndexedPage<Value, false>, Error> {
        self.PrepareList(responseId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenResponsesInputTokensResource<'a> {
    pub fn PrepareCount(
        &self,
        params: &GenResponsesInputTokensCountRequest,
    ) -> Result<IndexedRequest<GenResponsesInputTokenCountResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses/input_tokens",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "conversation",
                    "input",
                    "instructions",
                    "parallel_tool_calls",
                    "personality",
                    "previous_response_id",
                    "reasoning",
                    "text",
                    "tool_choice",
                    "tools",
                    "truncation",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Count(
        &self,
        params: &GenResponsesInputTokensCountRequest,
    ) -> Result<GenResponsesInputTokenCountResponse, Error> {
        self.PrepareCount(params)?.Send(self.client).await
    }
}

impl<'a> GenUploadsResource<'a> {
    pub fn PrepareCancel(&self, uploadId: &str) -> Result<IndexedRequest<GenUpload>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/uploads/{upload_id}/cancel",
                pathArgs: &[("upload_id", uploadId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Cancel(&self, uploadId: &str) -> Result<GenUpload, Error> {
        self.PrepareCancel(uploadId)?.Send(self.client).await
    }
    pub fn PrepareComplete(
        &self,
        uploadId: &str,
        params: &GenUploadsCompleteRequest,
    ) -> Result<IndexedRequest<GenUpload>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/uploads/{upload_id}/complete",
                pathArgs: &[("upload_id", uploadId)],
                fixedQuery: &[],
                bodyKeys: &["part_ids", "md5"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Complete(
        &self,
        uploadId: &str,
        params: &GenUploadsCompleteRequest,
    ) -> Result<GenUpload, Error> {
        self.PrepareComplete(uploadId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenUploadsCreateRequest,
    ) -> Result<IndexedRequest<GenUpload>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/uploads",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["bytes", "filename", "mime_type", "purpose", "expires_after"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(&self, params: &GenUploadsCreateRequest) -> Result<GenUpload, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
}

impl<'a> GenVectorStoresResource<'a> {
    pub fn FileBatches(&self) -> GenVectorStoresFileBatchesResource<'a> {
        GenVectorStoresFileBatchesResource {
            client: self.client,
        }
    }
    pub fn Files(&self) -> GenVectorStoresFilesResource<'a> {
        GenVectorStoresFilesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenVectorStoresCreateRequest,
    ) -> Result<IndexedRequest<GenVectorStore>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vector_stores",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "chunking_strategy",
                    "description",
                    "expires_after",
                    "file_ids",
                    "metadata",
                    "name",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Create(
        &self,
        params: &GenVectorStoresCreateRequest,
    ) -> Result<GenVectorStore, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        vectorStoreId: &str,
    ) -> Result<IndexedRequest<GenVectorStoreDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/vector_stores/{vector_store_id}",
                pathArgs: &[("vector_store_id", vectorStoreId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Delete(&self, vectorStoreId: &str) -> Result<GenVectorStoreDeleted, Error> {
        self.PrepareDelete(vectorStoreId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenVectorStoresListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenVectorStore, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vector_stores",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn List(
        &self,
        params: &GenVectorStoresListRequest,
    ) -> Result<IndexedPage<GenVectorStore, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        vectorStoreId: &str,
    ) -> Result<IndexedRequest<GenVectorStore>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vector_stores/{vector_store_id}",
                pathArgs: &[("vector_store_id", vectorStoreId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Retrieve(&self, vectorStoreId: &str) -> Result<GenVectorStore, Error> {
        self.PrepareRetrieve(vectorStoreId)?.Send(self.client).await
    }
    pub fn PrepareSearch(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresSearchRequest,
    ) -> Result<IndexedRequest<IndexedList<GenVectorStoreSearchResponse>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vector_stores/{vector_store_id}/search",
                pathArgs: &[("vector_store_id", vectorStoreId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "query",
                    "filters",
                    "max_num_results",
                    "ranking_options",
                    "rewrite_query",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Search(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresSearchRequest,
    ) -> Result<IndexedList<GenVectorStoreSearchResponse>, Error> {
        self.PrepareSearch(vectorStoreId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresUpdateRequest,
    ) -> Result<IndexedRequest<GenVectorStore>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vector_stores/{vector_store_id}",
                pathArgs: &[("vector_store_id", vectorStoreId)],
                fixedQuery: &[],
                bodyKeys: &["expires_after", "metadata", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Update(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresUpdateRequest,
    ) -> Result<GenVectorStore, Error> {
        self.PrepareUpdate(vectorStoreId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenVectorStoresFileBatchesResource<'a> {
    pub fn PrepareCancel(
        &self,
        vectorStoreId: &str,
        batchId: &str,
    ) -> Result<IndexedRequest<GenVectorStoresVectorStoreFileBatch>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vector_stores/{vector_store_id}/file_batches/{batch_id}/cancel",
                pathArgs: &[("vector_store_id", vectorStoreId), ("batch_id", batchId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Cancel(
        &self,
        vectorStoreId: &str,
        batchId: &str,
    ) -> Result<GenVectorStoresVectorStoreFileBatch, Error> {
        self.PrepareCancel(vectorStoreId, batchId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareCreate(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresFileBatchesCreateRequest,
    ) -> Result<IndexedRequest<GenVectorStoresVectorStoreFileBatch>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vector_stores/{vector_store_id}/file_batches",
                pathArgs: &[("vector_store_id", vectorStoreId)],
                fixedQuery: &[],
                bodyKeys: &["attributes", "chunking_strategy", "file_ids", "files"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Create(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresFileBatchesCreateRequest,
    ) -> Result<GenVectorStoresVectorStoreFileBatch, Error> {
        self.PrepareCreate(vectorStoreId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareListFiles(
        &self,
        vectorStoreId: &str,
        batchId: &str,
        params: &GenVectorStoresFileBatchesListFilesRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenVectorStoresVectorStoreFile, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vector_stores/{vector_store_id}/file_batches/{batch_id}/files",
                pathArgs: &[("vector_store_id", vectorStoreId), ("batch_id", batchId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "filter", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn ListFiles(
        &self,
        vectorStoreId: &str,
        batchId: &str,
        params: &GenVectorStoresFileBatchesListFilesRequest,
    ) -> Result<IndexedPage<GenVectorStoresVectorStoreFile, false>, Error> {
        self.PrepareListFiles(vectorStoreId, batchId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        vectorStoreId: &str,
        batchId: &str,
    ) -> Result<IndexedRequest<GenVectorStoresVectorStoreFileBatch>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vector_stores/{vector_store_id}/file_batches/{batch_id}",
                pathArgs: &[("vector_store_id", vectorStoreId), ("batch_id", batchId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Retrieve(
        &self,
        vectorStoreId: &str,
        batchId: &str,
    ) -> Result<GenVectorStoresVectorStoreFileBatch, Error> {
        self.PrepareRetrieve(vectorStoreId, batchId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenVectorStoresFilesResource<'a> {
    pub fn PrepareContent(
        &self,
        vectorStoreId: &str,
        fileId: &str,
    ) -> Result<IndexedRequest<IndexedList<GenVectorStoresFileContentResponse>>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vector_stores/{vector_store_id}/files/{file_id}/content",
                pathArgs: &[("vector_store_id", vectorStoreId), ("file_id", fileId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Content(
        &self,
        vectorStoreId: &str,
        fileId: &str,
    ) -> Result<IndexedList<GenVectorStoresFileContentResponse>, Error> {
        self.PrepareContent(vectorStoreId, fileId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareCreate(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresFilesCreateRequest,
    ) -> Result<IndexedRequest<GenVectorStoresVectorStoreFile>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vector_stores/{vector_store_id}/files",
                pathArgs: &[("vector_store_id", vectorStoreId)],
                fixedQuery: &[],
                bodyKeys: &["file_id", "attributes", "chunking_strategy"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Create(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresFilesCreateRequest,
    ) -> Result<GenVectorStoresVectorStoreFile, Error> {
        self.PrepareCreate(vectorStoreId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        vectorStoreId: &str,
        fileId: &str,
    ) -> Result<IndexedRequest<GenVectorStoresVectorStoreFileDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/vector_stores/{vector_store_id}/files/{file_id}",
                pathArgs: &[("vector_store_id", vectorStoreId), ("file_id", fileId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Delete(
        &self,
        vectorStoreId: &str,
        fileId: &str,
    ) -> Result<GenVectorStoresVectorStoreFileDeleted, Error> {
        self.PrepareDelete(vectorStoreId, fileId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresFilesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenVectorStoresVectorStoreFile, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vector_stores/{vector_store_id}/files",
                pathArgs: &[("vector_store_id", vectorStoreId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "filter", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn List(
        &self,
        vectorStoreId: &str,
        params: &GenVectorStoresFilesListRequest,
    ) -> Result<IndexedPage<GenVectorStoresVectorStoreFile, false>, Error> {
        self.PrepareList(vectorStoreId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        vectorStoreId: &str,
        fileId: &str,
    ) -> Result<IndexedRequest<GenVectorStoresVectorStoreFile>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vector_stores/{vector_store_id}/files/{file_id}",
                pathArgs: &[("vector_store_id", vectorStoreId), ("file_id", fileId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Retrieve(
        &self,
        vectorStoreId: &str,
        fileId: &str,
    ) -> Result<GenVectorStoresVectorStoreFile, Error> {
        self.PrepareRetrieve(vectorStoreId, fileId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        vectorStoreId: &str,
        fileId: &str,
        params: &GenVectorStoresFilesUpdateRequest,
    ) -> Result<IndexedRequest<GenVectorStoresVectorStoreFile>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vector_stores/{vector_store_id}/files/{file_id}",
                pathArgs: &[("vector_store_id", vectorStoreId), ("file_id", fileId)],
                fixedQuery: &[],
                bodyKeys: &["attributes"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))
    }
    pub async fn Update(
        &self,
        vectorStoreId: &str,
        fileId: &str,
        params: &GenVectorStoresFilesUpdateRequest,
    ) -> Result<GenVectorStoresVectorStoreFile, Error> {
        self.PrepareUpdate(vectorStoreId, fileId, params)?
            .Send(self.client)
            .await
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
impl std::fmt::Debug for GenAudioVoiceDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAutoFileChunkingStrategyParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAutoFileChunkingStrategyParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatchCreateParamsOutputExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchCreateParamsOutputExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatchObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatchStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatchesCreateRequestCompletionWindowLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchesCreateRequestCompletionWindowLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBatchesCreateRequestEndpointLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchesCreateRequestEndpointLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionAllowedToolChoiceParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAllowedToolChoiceParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenChatChatCompletionChoiceFinishReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChoiceFinishReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceCustomParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceCustomParamTypeLiteral { .. }")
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
impl std::fmt::Debug for GenChatChatCompletionStoreMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionStoreMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsModerationPolicyInputModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsModerationPolicyInputModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsModerationPolicyOutputModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsModerationPolicyOutputModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsPromptCacheOptionsModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsPromptCacheOptionsModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsWebSearchOptionsSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenChatCompletionCreateParamsWebSearchOptionsSearchContextSizeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsWebSearchOptionsUserLocationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsWebSearchOptionsUserLocationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestFunctionCallArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestFunctionCallArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestModelArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestModelArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestPromptCacheRetentionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestPromptCacheRetentionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestToolChoiceArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestToolChoiceArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsMessagesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsMessagesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFileDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileDeletedObjectLiteral { .. }")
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
impl std::fmt::Debug for GenFilesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFilesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionListResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionListResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionsRetrieveRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionsRetrieveRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEventLevelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEventLevelLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEventObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEventObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal { .. }")
    }
}
impl std::fmt::Debug
    for GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal { .. }",
        )
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobMethodTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobMethodTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsHyperparametersBatchSizeArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsHyperparametersBatchSizeArm0Literal { .. }")
    }
}
impl std::fmt::Debug
    for GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierArm0Literal
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierArm0Literal { .. }",
        )
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsHyperparametersNEpochsArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsHyperparametersNEpochsArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsIntegrationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsIntegrationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsMethodTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsMethodTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsFineTuningJobCheckpointObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsFineTuningJobCheckpointObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementHyperparametersParamReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementHyperparametersParamReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementHyperparametersReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementHyperparametersReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersMultiGraderParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersMultiGraderParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersMultiGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersMultiGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersPythonGraderParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersPythonGraderParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersPythonGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersPythonGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersScoreModelGraderParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersScoreModelGraderParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersScoreModelGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersScoreModelGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGraderOperationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGraderOperationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGraderParamOperationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGraderParamOperationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGraderParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGraderParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGraderEvaluationMetricLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGraderEvaluationMetricLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGraderParamEvaluationMetricLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGraderParamEvaluationMetricLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGraderParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGraderParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImageGenerateParamsSvgReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenerateParamsSvgReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestBackgroundLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestBackgroundLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestComplexityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestComplexityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestModelArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestModelArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestModerationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestModerationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestOutputFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestOutputFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestQualityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestQualityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestResponseFormatLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestResponseFormatLiteral { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestStyleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestStyleLiteral { .. }")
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
impl std::fmt::Debug for GenModelObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModelObjectLiteral { .. }")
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
impl std::fmt::Debug for GenModerationsCreateRequestModelArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationsCreateRequestModelArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenOtherFileChunkingStrategyObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenOtherFileChunkingStrategyObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactRequestPromptCacheRetentionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactRequestPromptCacheRetentionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactRequestServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactRequestServiceTierLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesCreateRequestIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequestIncludeItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCreateRequestModelArm2Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequestModelArm2Literal { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCreateRequestPromptCacheRetentionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequestPromptCacheRetentionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCreateRequestServiceTierValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequestServiceTierValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCreateRequestTruncationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequestTruncationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputItemsListRequestIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputItemsListRequestIncludeItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputItemsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputItemsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokenCountParamsTextVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountParamsTextVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesInputTokenCountParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokenCountResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokensCountRequestTruncationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokensCountRequestTruncationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseAccessProgramsCyberLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactParamsImageContextCompressionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactParamsImageContextCompressionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactParamsPromptCacheOptionsModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactParamsPromptCacheOptionsModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactParamsPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactParamsPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsAccessProgramsCyberLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsBackgroundOptionsCompletionWindowLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseCreateParamsBackgroundOptionsCompletionWindowLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsImageContextCompressionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsImageContextCompressionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsModerationPolicyInputModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsModerationPolicyInputModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsModerationPolicyOutputModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsModerationPolicyOutputModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsPromptCacheOptionsModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsPromptCacheOptionsModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseCreateParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsToolChoiceSpecificProgrammaticToolCallingParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseImageContextCompressionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImageContextCompressionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseIncompleteDetailsReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseIncompleteDetailsReasonLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseModelArm2Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseModelArm2Literal { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsCacheHitTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsCacheHitTypeLiteral { .. }")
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
impl std::fmt::Debug
    for GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFoundTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFoundTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsUnavailableTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsUnavailableTypeLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseTextConfigParamVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextConfigParamVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextConfigVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextConfigVerbosityLiteral { .. }")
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
impl std::fmt::Debug for GenResponsesResponseTruncationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTruncationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesRetrieveRequestIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesRetrieveRequestIncludeItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceAllowedModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowedModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceAllowedParamModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowedParamModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceAllowedParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowedParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceAllowedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceApplyPatchParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceApplyPatchParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceApplyPatchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceApplyPatchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceCustomParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceCustomParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceCustomTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceCustomTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceFunctionParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceFunctionParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceFunctionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceMcpParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceMcpParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceShellParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceShellParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceTypesParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceTypesParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceTypesTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceTypesTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsComparisonFilterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsComparisonFilterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsCompoundFilterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsCompoundFilterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoningContextLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoningContextLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoningExperimentalPersistentDeadlineLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoningExperimentalPersistentDeadlineLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoningGenerateSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoningGenerateSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsResponseFormatJSONObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsResponseFormatJSONObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsResponseFormatJSONSchemaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsResponseFormatJSONSchemaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsResponseFormatTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsResponseFormatTextTypeLiteral { .. }")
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
impl std::fmt::Debug for GenUploadCreateParamsExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadCreateParamsExpiresAfterAnchorLiteral { .. }")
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
impl std::fmt::Debug for GenUploadsCreateRequestPurposeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadsCreateRequestPurposeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreCreateParamsExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreCreateParamsExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchParamsRankingOptionsRankerLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchParamsRankingOptionsRankerLiteral { .. }")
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
impl std::fmt::Debug for GenVectorStoreUpdateParamsExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreUpdateParamsExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesListFilesRequestFilterLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesListFilesRequestFilterLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesListFilesRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesListFilesRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesListRequestFilterLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesListRequestFilterLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatchObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatchObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatchStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatchStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileLastErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileLastErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionPredictionContentParamContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionPredictionContentParamContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestFunctionCallUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestFunctionCallUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestModelUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestModelUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestResponseFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestResponseFormatUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestStopUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestStopUnion { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequestToolChoiceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequestToolChoiceUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderValidateResponseGraderUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderValidateResponseGraderUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGradersRunRequestGraderUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGradersRunRequestGraderUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGradersValidateRequestGraderUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGradersValidateRequestGraderUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersBatchSizeUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersBatchSizeUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersNEpochsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersNEpochsUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsHyperparametersBatchSizeUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsHyperparametersBatchSizeUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenFineTuningJobCreateParamsHyperparametersLearningRateMultiplierUnion { .. }",
        )
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsHyperparametersNEpochsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsHyperparametersNEpochsUnion { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequestModelUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequestModelUnion { .. }")
    }
}
impl std::fmt::Debug for GenModerationsCreateRequestInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationsCreateRequestInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenModerationsCreateRequestModelUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationsCreateRequestModelUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactRequestInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactRequestInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCreateRequestConversationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequestConversationUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCreateRequestInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequestInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokensCountRequestConversationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokensCountRequestConversationUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokensCountRequestInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokensCountRequestInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInstructionsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInstructionsUnion { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchResponseAttributesEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchResponseAttributesEntryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresCreateRequestChunkingStrategyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresCreateRequestChunkingStrategyUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesCreateRequestAttributesEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesCreateRequestAttributesEntryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesCreateRequestChunkingStrategyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesCreateRequestChunkingStrategyUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesCreateRequestAttributesEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesCreateRequestAttributesEntryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesCreateRequestChunkingStrategyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesCreateRequestChunkingStrategyUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesUpdateRequestAttributesEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesUpdateRequestAttributesEntryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresSearchRequestFiltersUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresSearchRequestFiltersUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresSearchRequestQueryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresSearchRequestQueryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileAttributesEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileAttributesEntryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileChunkingStrategyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileChunkingStrategyUnion { .. }")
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
impl std::fmt::Debug for GenAudioVoiceDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAutoFileChunkingStrategyParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAutoFileChunkingStrategyParam { .. }")
    }
}
impl std::fmt::Debug for GenBatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatch { .. }")
    }
}
impl std::fmt::Debug for GenBatchCreateParamsOutputExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchCreateParamsOutputExpiresAfter { .. }")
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
impl std::fmt::Debug for GenBatchRequestCounts {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchRequestCounts { .. }")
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
impl std::fmt::Debug for GenChatChatCompletionAudioParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionAudioParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChoice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChoice { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionChoiceLogprobs {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionChoiceLogprobs { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionDeleted { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionCallOptionParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionCallOptionParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionMessage { .. }")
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
impl std::fmt::Debug for GenChatChatCompletionNamedToolChoiceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionNamedToolChoiceParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionPredictionContentParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionPredictionContentParam { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionStoreMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionStoreMessage { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionStreamOptionsParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionStreamOptionsParam { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsFunction { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsModeration { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsModerationPolicy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsModerationPolicy { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsModerationPolicyInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsModerationPolicyInput { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsModerationPolicyOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsModerationPolicyOutput { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsWebSearchOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsWebSearchOptions { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsWebSearchOptionsUserLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsWebSearchOptionsUserLocation { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionCreateParamsWebSearchOptionsUserLocationApproximate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionCreateParamsWebSearchOptionsUserLocationApproximate { .. }")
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
impl std::fmt::Debug for GenFileDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileDeleted { .. }")
    }
}
impl std::fmt::Debug for GenFileObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFileObject { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderRunResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderRunResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderRunResponseMetadata {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderRunResponseMetadata { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderRunResponseMetadataErrors {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderRunResponseMetadataErrors { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderValidateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderValidateResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionListResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponseData { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersParam { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoMethodParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoMethodParam { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJob { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobError { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEvent { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobWandbIntegration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobWandbIntegration { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobWandbIntegrationObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobWandbIntegrationObject { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsIntegration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsIntegration { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsIntegrationWandb {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsIntegrationWandb { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobCreateParamsMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobCreateParamsMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsFineTuningJobCheckpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsFineTuningJobCheckpoint { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsFineTuningJobCheckpointMetrics {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsFineTuningJobCheckpointMetrics { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementHyperparametersParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementHyperparametersParam { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementMethodParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementMethodParam { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningSupervisedHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningSupervisedHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningSupervisedHyperparametersParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningSupervisedHyperparametersParam { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningSupervisedMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningSupervisedMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningSupervisedMethodParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningSupervisedMethodParam { .. }")
    }
}
impl std::fmt::Debug for GenGradersMultiGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersMultiGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersMultiGraderParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersMultiGraderParam { .. }")
    }
}
impl std::fmt::Debug for GenGradersPythonGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersPythonGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersPythonGraderParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersPythonGraderParam { .. }")
    }
}
impl std::fmt::Debug for GenGradersScoreModelGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersScoreModelGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersScoreModelGraderParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersScoreModelGraderParam { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGraderParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGraderParam { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGraderParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGraderParam { .. }")
    }
}
impl std::fmt::Debug for GenImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImage { .. }")
    }
}
impl std::fmt::Debug for GenImageGenerateParamsSvg {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenerateParamsSvg { .. }")
    }
}
impl std::fmt::Debug for GenImageGenerateParamsSvgReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImageGenerateParamsSvgReasoning { .. }")
    }
}
impl std::fmt::Debug for GenImagesResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesResponse { .. }")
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
impl std::fmt::Debug for GenOtherFileChunkingStrategyObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenOtherFileChunkingStrategyObject { .. }")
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
impl std::fmt::Debug for GenResponsesInputTokenCountParamsText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountParamsText { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesInputTokenCountParamsToolChoiceSpecificProgrammaticToolCallingParam
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountParamsToolChoiceSpecificProgrammaticToolCallingParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokenCountResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokenCountResponse { .. }")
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
impl std::fmt::Debug for GenResponsesResponseCompactParamsImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactParamsImage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCompactParamsPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCompactParamsPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConversation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConversation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseConversationParamParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseConversationParamParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsAccessPrograms {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsAccessPrograms { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsBackgroundOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsBackgroundOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsContextManagement {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsContextManagement { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsImage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsModeration { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsModerationPolicy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsModerationPolicy { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsModerationPolicyInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsModerationPolicyInput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsModerationPolicyOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsModerationPolicyOutput { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsStorageRouting {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsStorageRouting { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseCreateParamsStreamOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseCreateParamsStreamOptions { .. }")
    }
}
impl std::fmt::Debug
    for GenResponsesResponseCreateParamsToolChoiceSpecificProgrammaticToolCallingParam
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenResponsesResponseCreateParamsToolChoiceSpecificProgrammaticToolCallingParam { .. }",
        )
    }
}
impl std::fmt::Debug for GenResponsesResponseError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseError { .. }")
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
impl std::fmt::Debug for GenResponsesResponseImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseImage { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseIncompleteDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseIncompleteDetails { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseInputTransformation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseInputTransformation { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseModeration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseModeration { .. }")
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
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsCacheMiss {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsCacheMiss { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsComparisonResponseNotFound { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheDiagnosticsUnavailable {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheDiagnosticsUnavailable { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextConfig { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseTextConfigParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseTextConfigParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponseToolChoiceSpecificProgrammaticToolCallingParam { .. }")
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
impl std::fmt::Debug for GenResponsesToolChoiceAllowedParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceAllowedParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceApplyPatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceApplyPatch { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceApplyPatchParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceApplyPatchParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceCustom { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceCustomParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceCustomParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceFunction { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceFunctionParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceFunctionParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceMcp { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceMcpParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceMcpParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceShell { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceShellParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceShellParam { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceTypes {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceTypes { .. }")
    }
}
impl std::fmt::Debug for GenResponsesToolChoiceTypesParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesToolChoiceTypesParam { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsComparisonFilter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsComparisonFilter { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsCompoundFilter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsCompoundFilter { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoning { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoningExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoningExperimental { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsReasoningExperimentalPersistent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsReasoningExperimentalPersistent { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsResponseFormatJSONObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsResponseFormatJSONObject { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsResponseFormatJSONSchema {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsResponseFormatJSONSchema { .. }")
    }
}
impl std::fmt::Debug for GenSharedParamsResponseFormatText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedParamsResponseFormatText { .. }")
    }
}
impl std::fmt::Debug for GenSharedReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedReasoning { .. }")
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
impl std::fmt::Debug for GenUpload {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUpload { .. }")
    }
}
impl std::fmt::Debug for GenUploadCreateParamsExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadCreateParamsExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenVectorStore {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStore { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreCreateParamsExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreCreateParamsExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreDeleted { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreFileCounts {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreFileCounts { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchParamsRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchParamsRankingOptions { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchResponse { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreSearchResponseContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreSearchResponseContent { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoreUpdateParamsExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoreUpdateParamsExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchCreateParamsFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchCreateParamsFile { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileContentResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileContentResponse { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFile { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatch { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatchFileCounts {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatchFileCounts { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileDeleted { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileLastError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileLastError { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsentsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsentsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsentsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsentsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsentsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsentsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoiceConsentsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoiceConsentsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAudioVoicesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAudioVoicesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBatchesCancelRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchesCancelRequest { .. }")
    }
}
impl std::fmt::Debug for GenBatchesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBatchesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBatchesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBatchesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsMessagesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsMessagesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenChatCompletionsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatCompletionsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenFilesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFilesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenFilesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFilesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenFilesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFilesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGradersRunRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGradersRunRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGradersValidateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGradersValidateRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsCancelRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsCancelRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsCheckpointsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsCheckpointsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsListEventsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsListEventsRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsPauseRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsPauseRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsResumeRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsResumeRequest { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenImagesGenerateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenImagesGenerateRequest { .. }")
    }
}
impl std::fmt::Debug for GenModelsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModelsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenModelsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModelsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenModelsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModelsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenModerationsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenModerationsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCancelRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCancelRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCompactRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCompactRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputItemsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputItemsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesInputTokensCountRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesInputTokensCountRequest { .. }")
    }
}
impl std::fmt::Debug for GenResponsesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenUploadsCancelRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadsCancelRequest { .. }")
    }
}
impl std::fmt::Debug for GenUploadsCompleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadsCompleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenUploadsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenUploadsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesCancelRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesCancelRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesListFilesRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesListFilesRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileBatchesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileBatchesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesContentRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesContentRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFilesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFilesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresListRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresSearchRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresSearchRequest { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresUpdateRequest { .. }")
    }
}
