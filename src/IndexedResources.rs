// Deterministic source-derived bindings; see docs/IndexedRouteContracts.json.
use crate::IndexedRequestModule::{IndexedRoute, PrepareIndexed};
use crate::Models::Optional;
use crate::{Client, Error, IndexedPage, IndexedRequest, RequiredNullable, SseStream};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCompactedResponseImageContextCompressionLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCompactedResponseObjectLiteral {
    #[serde(rename = "response.compaction")]
    ResponseCompaction,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseImageContextCompressionLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTransformationActionLiteral {
    #[serde(rename = "removed")]
    Removed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseInputTransformationTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseObjectLiteral {
    #[serde(rename = "response")]
    Response,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsePromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsePromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponsePromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseTextConfigParamVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseTextConfigVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaResponseTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCompactParamsImageContextCompressionLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCompactParamsPromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCompactParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCompactParamsReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCompactParamsReasoningEffortLiteral {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCompactParamsReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCompactParamsReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsBackgroundOptionsCompletionWindowLiteral {
    #[serde(rename = "soonest")]
    Soonest,
    #[serde(rename = "2h")]
    Value2h,
    #[serde(rename = "8h")]
    Value8h,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsImageContextCompressionLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsPromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsReasoningEffortLiteral {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponseCreateParamsReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCancelRequestBetasItemLiteral {
    #[serde(rename = "responses_multi_agent=v1")]
    ResponsesMultiAgentV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCompactRequestBetasItemLiteral {
    #[serde(rename = "responses_multi_agent=v1")]
    ResponsesMultiAgentV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCompactRequestPromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCompactRequestServiceTierLiteral {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCreateRequestBetasItemLiteral {
    #[serde(rename = "responses_multi_agent=v1")]
    ResponsesMultiAgentV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCreateRequestPromptCacheRetentionLiteral {
    #[serde(rename = "in_memory")]
    InMemory,
    #[serde(rename = "24h")]
    Value24h,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCreateRequestServiceTierValueLiteral {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesCreateRequestTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesDeleteRequestBetasItemLiteral {
    #[serde(rename = "responses_multi_agent=v1")]
    ResponsesMultiAgentV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputItemsListRequestBetasItemLiteral {
    #[serde(rename = "responses_multi_agent=v1")]
    ResponsesMultiAgentV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokenCountParamsReasoningContextLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "current_turn")]
    CurrentTurn,
    #[serde(rename = "all_turns")]
    AllTurns,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokenCountParamsReasoningEffortLiteral {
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokenCountParamsReasoningGenerateSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokenCountParamsReasoningSummaryLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokenCountParamsTextVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokenCountResponseObjectLiteral {
    #[serde(rename = "response.input_tokens")]
    ResponseInputTokens,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokensCountRequestBetasItemLiteral {
    #[serde(rename = "responses_multi_agent=v1")]
    ResponsesMultiAgentV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesInputTokensCountRequestTruncationLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesRetrieveRequestBetasItemLiteral {
    #[serde(rename = "responses_multi_agent=v1")]
    ResponsesMultiAgentV1,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenCompletionChoiceFinishReasonLiteral {
    #[serde(rename = "stop")]
    Stop,
    #[serde(rename = "length")]
    Length,
    #[serde(rename = "content_filter")]
    ContentFilter,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenCompletionObjectLiteral {
    #[serde(rename = "text_completion")]
    TextCompletion,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationDeletedResourceObjectLiteral {
    #[serde(rename = "conversation.deleted")]
    ConversationDeleted,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationItemListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsConversationObjectLiteral {
    #[serde(rename = "conversation")]
    Conversation,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenConversationsItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenDecisionCreateParamsPromptCacheOptionsModeLiteral {
    #[serde(rename = "implicit")]
    Implicit,
    #[serde(rename = "explicit")]
    Explicit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenDecisionCreateParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalCreateResponseObjectLiteral {
    #[serde(rename = "eval")]
    Eval,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalListResponseObjectLiteral {
    #[serde(rename = "eval")]
    Eval,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalRetrieveResponseObjectLiteral {
    #[serde(rename = "eval")]
    Eval,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalUpdateResponseObjectLiteral {
    #[serde(rename = "eval")]
    Eval,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsListRequestOrderByLiteral {
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "updated_at")]
    UpdatedAt,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunCancelResponseObjectLiteral {
    #[serde(rename = "eval.run")]
    EvalRun,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunCreateResponseObjectLiteral {
    #[serde(rename = "eval.run")]
    EvalRun,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunListResponseObjectLiteral {
    #[serde(rename = "eval.run")]
    EvalRun,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunRetrieveResponseObjectLiteral {
    #[serde(rename = "eval.run")]
    EvalRun,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunsListRequestStatusLiteral {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "canceled")]
    Canceled,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunsOutputItemListResponseObjectLiteral {
    #[serde(rename = "eval.run.output_item")]
    EvalRunOutputItem,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunsOutputItemRetrieveResponseObjectLiteral {
    #[serde(rename = "eval.run.output_item")]
    EvalRunOutputItem,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunsOutputItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsRunsOutputItemsListRequestStatusLiteral {
    #[serde(rename = "fail")]
    Fail,
    #[serde(rename = "pass")]
    Pass,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenSafetySafetyAlertErrorTypeLiteral {
    #[serde(rename = "potentially_unintended_data_transfer")]
    PotentiallyUnintendedDataTransfer,
    #[serde(rename = "potentially_unintended_data_access")]
    PotentiallyUnintendedDataAccess,
    #[serde(rename = "potentially_unintended_destructive_activity")]
    PotentiallyUnintendedDestructiveActivity,
    #[serde(rename = "other")]
    Other,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenSafetySafetyAlertObjectLiteral {
    #[serde(rename = "safety.alert")]
    SafetyAlert,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenSafetySafetyCaseNoticeTypeLiteral {
    #[serde(rename = "warning")]
    Warning,
    #[serde(rename = "deactivation")]
    Deactivation,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenSafetySafetyCaseObjectLiteral {
    #[serde(rename = "safety.case")]
    SafetyCase,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaBetaResponseInstructionsUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaResponsesCompactRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaResponsesInputTokensCountRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenCompletionsCreateRequestPromptUnion {
    Alternative1(String),
    Alternative2(Vec<String>),
    Alternative3(Vec<i64>),
    Alternative4(Vec<Vec<i64>>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenCompletionsCreateRequestStopUnion {
    Alternative1(String),
    Alternative2(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenDecisionsCreateRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaCompactedResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenBetaBetaCompactedResponseObjectLiteral,
    pub output: Vec<Value>,
    pub usage: Box<GenBetaBetaResponseUsage>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub image: Optional<Box<GenBetaBetaCompactedResponseImage>>,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaCompactedResponseImage {
    #[serde(rename = "context_compression")]
    pub contextCompression: GenBetaBetaCompactedResponseImageContextCompressionLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseAccessPrograms {
    pub cyber: GenBetaBetaResponseAccessProgramsCyberLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseConversation {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseImage {
    #[serde(rename = "context_compression")]
    pub contextCompression: GenBetaBetaResponseImageContextCompressionLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseIncompleteDetails {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<GenBetaBetaResponseIncompleteDetailsReasonLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseInputTransformation {
    pub id: String,
    pub action: GenBetaBetaResponseInputTransformationActionLiteral,
    pub reason: GenBetaBetaResponseInputTransformationReasonLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaResponseInputTransformationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseModeration {
    pub input: Value,
    pub output: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsePrompt {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub variables: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponsePromptParam {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub variables: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseReasoningExperimental {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub persistent: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenBetaBetaResponseTextConfigVerbosityLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseTextConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenBetaBetaResponseTextConfigParamVerbosityLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolUsage {
    #[serde(rename = "image_gen")]
    pub imageGen: Box<GenBetaBetaResponseToolUsageImageGen>,
    #[serde(rename = "web_search")]
    pub webSearch: Box<GenBetaBetaResponseToolUsageWebSearch>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseToolUsageWebSearch {
    #[serde(rename = "num_requests")]
    pub numRequests: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaResponseUsageOutputTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCompactParamsImage {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "context_compression"
    )]
    pub contextCompression: Option<GenBetaResponseCompactParamsImageContextCompressionLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCompactParamsPromptCacheOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<GenBetaResponseCompactParamsPromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenBetaResponseCompactParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCompactParamsReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenBetaResponseCompactParamsReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaResponseCompactParamsReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Box<GenBetaResponseCompactParamsReasoningExperimental>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "generate_summary"
    )]
    pub generateSummary: Optional<GenBetaResponseCompactParamsReasoningGenerateSummaryLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenBetaResponseCompactParamsReasoningSummaryLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCompactParamsReasoningExperimental {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persistent: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsAccessPrograms {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cyber: Option<GenBetaResponseCreateParamsAccessProgramsCyberLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsBackgroundOptions {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "completion_window"
    )]
    pub completionWindow:
        Option<GenBetaResponseCreateParamsBackgroundOptionsCompletionWindowLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "continuation_id"
    )]
    pub continuationId: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsContextManagement {
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "compact_threshold"
    )]
    pub compactThreshold: Optional<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsImage {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "context_compression"
    )]
    pub contextCompression: Option<GenBetaResponseCreateParamsImageContextCompressionLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsModeration {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub policy: Optional<Box<GenBetaResponseCreateParamsModerationPolicy>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsModerationPolicy {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsMultiAgent {
    pub enabled: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_concurrent_subagents"
    )]
    pub maxConcurrentSubagents: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsPromptCacheOptions {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "comparison_response_id"
    )]
    pub comparisonResponseId: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<GenBetaResponseCreateParamsPromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prewarm: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenBetaResponseCreateParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenBetaResponseCreateParamsReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaResponseCreateParamsReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Box<GenBetaResponseCreateParamsReasoningExperimental>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "generate_summary"
    )]
    pub generateSummary: Optional<GenBetaResponseCreateParamsReasoningGenerateSummaryLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenBetaResponseCreateParamsReasoningSummaryLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsReasoningExperimental {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persistent: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsStorageRouting {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "routing_key"
    )]
    pub routingKey: Optional<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponseCreateParamsStreamOptions {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_obfuscation"
    )]
    pub includeObfuscation: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesInputTokenCountParamsReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub context: Optional<GenBetaResponsesInputTokenCountParamsReasoningContextLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaResponsesInputTokenCountParamsReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Box<GenBetaResponsesInputTokenCountParamsReasoningExperimental>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "generate_summary"
    )]
    pub generateSummary:
        Optional<GenBetaResponsesInputTokenCountParamsReasoningGenerateSummaryLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenBetaResponsesInputTokenCountParamsReasoningSummaryLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesInputTokenCountParamsReasoningExperimental {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub persistent: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesInputTokenCountParamsText {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenBetaResponsesInputTokenCountParamsTextVerbosityLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesInputTokenCountResponse {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    pub object: GenBetaResponsesInputTokenCountResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenCompletion {
    pub id: String,
    pub choices: Vec<Box<GenCompletionChoice>>,
    pub created: i64,
    pub model: String,
    pub object: GenCompletionObjectLiteral,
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenCompletionChoice {
    #[serde(rename = "finish_reason")]
    pub finishReason: GenCompletionChoiceFinishReasonLiteral,
    pub index: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<Value>,
    pub text: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversation {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub metadata: Value,
    pub object: GenConversationsConversationObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationDeletedResource {
    pub id: String,
    pub deleted: bool,
    pub object: GenConversationsConversationDeletedResourceObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsConversationItemList {
    pub data: Vec<Value>,
    #[serde(rename = "first_id")]
    pub firstId: String,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(rename = "last_id")]
    pub lastId: String,
    pub object: GenConversationsConversationItemListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenDecision {
    pub answers: Vec<Value>,
    pub model: String,
    pub usage: Box<GenDecisionUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenDecisionCreateParamsPromptCacheOptions {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<GenDecisionCreateParamsPromptCacheOptionsModeLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenDecisionCreateParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenDecisionUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenDecisionUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "output_tokens_details")]
    pub outputTokensDetails: Box<GenDecisionUsageOutputTokensDetails>,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenDecisionUsageInputTokensDetails {
    #[serde(rename = "cache_write_tokens")]
    pub cacheWriteTokens: i64,
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenDecisionUsageOutputTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalCreateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source_config")]
    pub dataSourceConfig: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub name: String,
    pub object: GenEvalCreateResponseObjectLiteral,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalDeleteResponse {
    pub deleted: bool,
    #[serde(rename = "eval_id")]
    pub evalId: String,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalListResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source_config")]
    pub dataSourceConfig: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub name: String,
    pub object: GenEvalListResponseObjectLiteral,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalRetrieveResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source_config")]
    pub dataSourceConfig: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub name: String,
    pub object: GenEvalRetrieveResponseObjectLiteral,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalUpdateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source_config")]
    pub dataSourceConfig: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub name: String,
    pub object: GenEvalUpdateResponseObjectLiteral,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsEvalAPIError {
    pub code: String,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCancelResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source")]
    pub dataSource: Value,
    pub error: Box<GenEvalsEvalAPIError>,
    #[serde(rename = "eval_id")]
    pub evalId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: String,
    pub name: String,
    pub object: GenEvalsRunCancelResponseObjectLiteral,
    #[serde(rename = "per_model_usage")]
    pub perModelUsage: Vec<Box<GenEvalsRunCancelResponsePerModelUsage>>,
    #[serde(rename = "per_testing_criteria_results")]
    pub perTestingCriteriaResults: Vec<Box<GenEvalsRunCancelResponsePerTestingCriteriaResult>>,
    #[serde(rename = "report_url")]
    pub reportUrl: String,
    #[serde(rename = "result_counts")]
    pub resultCounts: Box<GenEvalsRunCancelResponseResultCounts>,
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCancelResponsePerModelUsage {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "invocation_count")]
    pub invocationCount: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "model_name"
    )]
    pub runModelName: Option<String>,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCancelResponsePerTestingCriteriaResult {
    pub failed: i64,
    pub passed: i64,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCancelResponseResultCounts {
    pub errored: i64,
    pub failed: i64,
    pub passed: i64,
    pub total: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCreateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source")]
    pub dataSource: Value,
    pub error: Box<GenEvalsEvalAPIError>,
    #[serde(rename = "eval_id")]
    pub evalId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: String,
    pub name: String,
    pub object: GenEvalsRunCreateResponseObjectLiteral,
    #[serde(rename = "per_model_usage")]
    pub perModelUsage: Vec<Box<GenEvalsRunCreateResponsePerModelUsage>>,
    #[serde(rename = "per_testing_criteria_results")]
    pub perTestingCriteriaResults: Vec<Box<GenEvalsRunCreateResponsePerTestingCriteriaResult>>,
    #[serde(rename = "report_url")]
    pub reportUrl: String,
    #[serde(rename = "result_counts")]
    pub resultCounts: Box<GenEvalsRunCreateResponseResultCounts>,
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCreateResponsePerModelUsage {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "invocation_count")]
    pub invocationCount: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "model_name"
    )]
    pub runModelName: Option<String>,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCreateResponsePerTestingCriteriaResult {
    pub failed: i64,
    pub passed: i64,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunCreateResponseResultCounts {
    pub errored: i64,
    pub failed: i64,
    pub passed: i64,
    pub total: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunDeleteResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub deleted: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "run_id"
    )]
    pub runId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunListResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source")]
    pub dataSource: Value,
    pub error: Box<GenEvalsEvalAPIError>,
    #[serde(rename = "eval_id")]
    pub evalId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: String,
    pub name: String,
    pub object: GenEvalsRunListResponseObjectLiteral,
    #[serde(rename = "per_model_usage")]
    pub perModelUsage: Vec<Box<GenEvalsRunListResponsePerModelUsage>>,
    #[serde(rename = "per_testing_criteria_results")]
    pub perTestingCriteriaResults: Vec<Box<GenEvalsRunListResponsePerTestingCriteriaResult>>,
    #[serde(rename = "report_url")]
    pub reportUrl: String,
    #[serde(rename = "result_counts")]
    pub resultCounts: Box<GenEvalsRunListResponseResultCounts>,
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunListResponsePerModelUsage {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "invocation_count")]
    pub invocationCount: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "model_name"
    )]
    pub runModelName: Option<String>,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunListResponsePerTestingCriteriaResult {
    pub failed: i64,
    pub passed: i64,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunListResponseResultCounts {
    pub errored: i64,
    pub failed: i64,
    pub passed: i64,
    pub total: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunRetrieveResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "data_source")]
    pub dataSource: Value,
    pub error: Box<GenEvalsEvalAPIError>,
    #[serde(rename = "eval_id")]
    pub evalId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: String,
    pub name: String,
    pub object: GenEvalsRunRetrieveResponseObjectLiteral,
    #[serde(rename = "per_model_usage")]
    pub perModelUsage: Vec<Box<GenEvalsRunRetrieveResponsePerModelUsage>>,
    #[serde(rename = "per_testing_criteria_results")]
    pub perTestingCriteriaResults: Vec<Box<GenEvalsRunRetrieveResponsePerTestingCriteriaResult>>,
    #[serde(rename = "report_url")]
    pub reportUrl: String,
    #[serde(rename = "result_counts")]
    pub resultCounts: Box<GenEvalsRunRetrieveResponseResultCounts>,
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunRetrieveResponsePerModelUsage {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "invocation_count")]
    pub invocationCount: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "model_name"
    )]
    pub runModelName: Option<String>,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunRetrieveResponsePerTestingCriteriaResult {
    pub failed: i64,
    pub passed: i64,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunRetrieveResponseResultCounts {
    pub errored: i64,
    pub failed: i64,
    pub passed: i64,
    pub total: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemListResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "datasource_item")]
    pub datasourceItem: BTreeMap<String, Value>,
    #[serde(rename = "datasource_item_id")]
    pub datasourceItemId: i64,
    #[serde(rename = "eval_id")]
    pub evalId: String,
    pub object: GenEvalsRunsOutputItemListResponseObjectLiteral,
    pub results: Vec<Box<GenEvalsRunsOutputItemListResponseResult>>,
    #[serde(rename = "run_id")]
    pub runId: String,
    pub sample: Box<GenEvalsRunsOutputItemListResponseSample>,
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemListResponseResult {
    pub name: String,
    pub passed: bool,
    pub score: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub sample: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemListResponseSample {
    pub error: Box<GenEvalsEvalAPIError>,
    #[serde(rename = "finish_reason")]
    pub finishReason: String,
    pub input: Vec<Value>,
    #[serde(rename = "max_completion_tokens")]
    pub maxCompletionTokens: i64,
    pub model: String,
    pub output: Vec<Value>,
    pub seed: i64,
    pub temperature: f64,
    #[serde(rename = "top_p")]
    pub topP: f64,
    pub usage: Box<GenEvalsRunsOutputItemListResponseSampleUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemListResponseSampleUsage {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemRetrieveResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "datasource_item")]
    pub datasourceItem: BTreeMap<String, Value>,
    #[serde(rename = "datasource_item_id")]
    pub datasourceItemId: i64,
    #[serde(rename = "eval_id")]
    pub evalId: String,
    pub object: GenEvalsRunsOutputItemRetrieveResponseObjectLiteral,
    pub results: Vec<Box<GenEvalsRunsOutputItemRetrieveResponseResult>>,
    #[serde(rename = "run_id")]
    pub runId: String,
    pub sample: Box<GenEvalsRunsOutputItemRetrieveResponseSample>,
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemRetrieveResponseResult {
    pub name: String,
    pub passed: bool,
    pub score: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub sample: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemRetrieveResponseSample {
    pub error: Box<GenEvalsEvalAPIError>,
    #[serde(rename = "finish_reason")]
    pub finishReason: String,
    pub input: Vec<Value>,
    #[serde(rename = "max_completion_tokens")]
    pub maxCompletionTokens: i64,
    pub model: String,
    pub output: Vec<Value>,
    pub seed: i64,
    pub temperature: f64,
    #[serde(rename = "top_p")]
    pub topP: f64,
    pub usage: Box<GenEvalsRunsOutputItemRetrieveResponseSampleUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemRetrieveResponseSampleUsage {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenSafetySafetyAlert {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "error_type")]
    pub errorType: GenSafetySafetyAlertErrorTypeLiteral,
    pub model: String,
    pub object: GenSafetySafetyAlertObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(rename = "request_id")]
    pub requestId: String,
    #[serde(rename = "request_paused")]
    pub requestPaused: bool,
    #[serde(rename = "response_id")]
    pub responseId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "detailed_explanation"
    )]
    pub detailedExplanation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenSafetySafetyCase {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "entity_identifier")]
    pub entityIdentifier: String,
    pub notice: Box<GenSafetySafetyCaseNotice>,
    pub object: GenSafetySafetyCaseObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenSafetySafetyCaseNotice {
    #[serde(rename = "type")]
    pub wireType: GenSafetySafetyCaseNoticeTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesCancelRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "openai-beta"
    )]
    pub betas: Option<Vec<GenBetaResponsesCancelRequestBetasItemLiteral>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesCompactRequest {
    pub model: RequiredNullable<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenBetaResponsesCompactRequestServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Box<GenBetaResponseCompactParamsImage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<GenBetaResponsesCompactRequestInputUnion>,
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
    pub promptCacheOptions: Optional<Box<GenBetaResponseCompactParamsPromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention: Optional<GenBetaResponsesCompactRequestPromptCacheRetentionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaResponseCompactParamsReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "openai-beta"
    )]
    pub betas: Option<Vec<GenBetaResponsesCompactRequestBetasItemLiteral>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<Option<GenBetaResponsesCreateRequestServiceTierValueLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "access_programs"
    )]
    pub accessPrograms: Option<Box<GenBetaResponseCreateParamsAccessPrograms>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "background_options"
    )]
    pub backgroundOptions: Option<Box<GenBetaResponseCreateParamsBackgroundOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "context_management"
    )]
    pub contextManagement: Optional<Vec<Box<GenBetaResponseCreateParamsContextManagement>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Box<GenBetaResponseCreateParamsImage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub include: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Value>,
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
    pub moderation: Optional<Box<GenBetaResponseCreateParamsModeration>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "multi_agent"
    )]
    pub multiAgent: Optional<Box<GenBetaResponseCreateParamsMultiAgent>>,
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
    pub prompt: Optional<Box<GenBetaBetaResponsePromptParam>>,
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
    pub promptCacheOptions: Option<Box<GenBetaResponseCreateParamsPromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_retention"
    )]
    pub promptCacheRetention: Optional<GenBetaResponsesCreateRequestPromptCacheRetentionLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaResponseCreateParamsReasoning>>,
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
    pub storageRouting: Optional<Box<GenBetaResponseCreateParamsStorageRouting>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_options"
    )]
    pub streamOptions: Optional<Box<GenBetaResponseCreateParamsStreamOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<Box<GenBetaBetaResponseTextConfigParam>>,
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
    pub truncation: Optional<GenBetaResponsesCreateRequestTruncationLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "openai-beta"
    )]
    pub betas: Option<Vec<GenBetaResponsesCreateRequestBetasItemLiteral>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesDeleteRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "openai-beta"
    )]
    pub betas: Option<Vec<GenBetaResponsesDeleteRequestBetasItemLiteral>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesInputItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaResponsesInputItemsListRequestOrderLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "openai-beta"
    )]
    pub betas: Option<Vec<GenBetaResponsesInputItemsListRequestBetasItemLiteral>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesInputTokensCountRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub conversation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<GenBetaResponsesInputTokensCountRequestInputUnion>,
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
    pub reasoning: Optional<Box<GenBetaResponsesInputTokenCountParamsReasoning>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaResponsesInputTokenCountParamsText>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncation: Option<GenBetaResponsesInputTokensCountRequestTruncationLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "openai-beta"
    )]
    pub betas: Option<Vec<GenBetaResponsesInputTokensCountRequestBetasItemLiteral>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesRetrieveRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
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
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "openai-beta"
    )]
    pub betas: Option<Vec<GenBetaResponsesRetrieveRequestBetasItemLiteral>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenCompletionsCreateRequest {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    pub prompt: RequiredNullable<GenCompletionsCreateRequestPromptUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "best_of"
    )]
    pub bestOf: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub echo: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frequency_penalty"
    )]
    pub frequencyPenalty: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "logit_bias"
    )]
    pub logitBias: Optional<BTreeMap<String, i64>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logprobs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_tokens"
    )]
    pub maxTokens: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub n: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "presence_penalty"
    )]
    pub presencePenalty: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub seed: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stop: Optional<GenCompletionsCreateRequestStopUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "stream_options"
    )]
    pub streamOptions: Optional<Box<GenChatChatCompletionStreamOptionsParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub suffix: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsCreateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub items: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsDeleteRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsItemsCreateRequest {
    pub items: Vec<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsItemsDeleteRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenConversationsItemsListRequestOrderLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsItemsRetrieveRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsRetrieveRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenConversationsUpdateRequest {
    pub metadata: RequiredNullable<BTreeMap<String, String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenDecisionsCreateRequest {
    pub model: String,
    pub input: GenDecisionsCreateRequestInputUnion,
    pub questions: Vec<Value>,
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
    pub promptCacheOptions: Optional<Box<GenDecisionCreateParamsPromptCacheOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateRequest {
    #[serde(rename = "data_source_config")]
    pub dataSourceConfig: Value,
    #[serde(rename = "testing_criteria")]
    pub testingCriteria: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsDeleteRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenEvalsListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "order_by")]
    pub orderBy: Option<GenEvalsListRequestOrderByLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRetrieveRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsCancelRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsCreateRequest {
    #[serde(rename = "data_source")]
    pub dataSource: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsDeleteRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenEvalsRunsListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<GenEvalsRunsListRequestStatusLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenEvalsRunsOutputItemsListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<GenEvalsRunsOutputItemsListRequestStatusLiteral>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsOutputItemsRetrieveRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsRunsRetrieveRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenSafetyAlertsRetrieveRequest {}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenSafetyCasesRetrieveRequest {}

pub struct GenBetaResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaResponsesResource<'a> {
    client: &'a Client,
}
pub struct GenBetaResponsesInputItemsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaResponsesInputTokensResource<'a> {
    client: &'a Client,
}
pub struct GenCompletionsResource<'a> {
    client: &'a Client,
}
pub struct GenConversationsResource<'a> {
    client: &'a Client,
}
pub struct GenConversationsItemsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenDecisionsResource<'a> {
    client: &'a Client,
}
pub struct GenEvalsResource<'a> {
    client: &'a Client,
}
pub struct GenEvalsRunsResource<'a> {
    client: &'a Client,
}
pub struct GenEvalsRunsOutputItemsResource<'a> {
    client: &'a Client,
}
pub struct GenSafetyResource<'a> {
    client: &'a Client,
}
pub struct GenSafetyAlertsResource<'a> {
    client: &'a Client,
}
pub struct GenSafetyCasesResource<'a> {
    client: &'a Client,
}
impl Client {
    pub fn Beta(&self) -> GenBetaResource<'_> {
        GenBetaResource { client: self }
    }
    pub fn Completions(&self) -> GenCompletionsResource<'_> {
        GenCompletionsResource { client: self }
    }
    pub fn Conversations(&self) -> GenConversationsResource<'_> {
        GenConversationsResource { client: self }
    }
    pub fn Decisions(&self) -> GenDecisionsResource<'_> {
        GenDecisionsResource { client: self }
    }
    pub fn Evals(&self) -> GenEvalsResource<'_> {
        GenEvalsResource { client: self }
    }
    pub fn Safety(&self) -> GenSafetyResource<'_> {
        GenSafetyResource { client: self }
    }
}

impl<'a> GenBetaResource<'a> {
    pub fn Responses(&self) -> GenBetaResponsesResource<'a> {
        GenBetaResponsesResource {
            client: self.client,
        }
    }
}

impl<'a> GenBetaResponsesResource<'a> {
    pub fn InputItems(&self) -> GenBetaResponsesInputItemsResource<'a> {
        GenBetaResponsesInputItemsResource {
            client: self.client,
        }
    }
    pub fn InputTokens(&self) -> GenBetaResponsesInputTokensResource<'a> {
        GenBetaResponsesInputTokensResource {
            client: self.client,
        }
    }
    pub fn PrepareCancel(
        &self,
        responseId: &str,
        params: &GenBetaResponsesCancelRequest,
    ) -> Result<IndexedRequest<GenBetaBetaResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses/{response_id}/cancel",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[("beta", "true")],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: Some("openai-beta"),
            },
            values,
        )
    }
    pub async fn Cancel(
        &self,
        responseId: &str,
        params: &GenBetaResponsesCancelRequest,
    ) -> Result<GenBetaBetaResponse, Error> {
        self.PrepareCancel(responseId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareCompact(
        &self,
        params: &GenBetaResponsesCompactRequest,
    ) -> Result<IndexedRequest<GenBetaBetaCompactedResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses/compact",
                pathArgs: &[],
                fixedQuery: &[("beta", "true")],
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
                betaKey: Some("openai-beta"),
            },
            values,
        )
    }
    pub async fn Compact(
        &self,
        params: &GenBetaResponsesCompactRequest,
    ) -> Result<GenBetaBetaCompactedResponse, Error> {
        self.PrepareCompact(params)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaResponsesCreateRequest,
    ) -> Result<IndexedRequest<GenBetaBetaResponse>, Error> {
        let values = serde_json::to_value(params)?;
        if values.get("stream").and_then(Value::as_bool) == Some(true) {
            return Err(Error::InvalidRequest("Use the streaming operation".into()));
        }
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses",
                pathArgs: &[],
                fixedQuery: &[("beta", "true")],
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
                    "multi_agent",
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
                betaKey: Some("openai-beta"),
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenBetaResponsesCreateRequest,
    ) -> Result<GenBetaBetaResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub async fn CreateStream(
        &self,
        params: &GenBetaResponsesCreateRequest,
    ) -> Result<SseStream, Error> {
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenBetaBetaResponse>(
            IndexedRoute {
                method: Method::POST,
                path: "/responses",
                pathArgs: &[],
                fixedQuery: &[("beta", "true")],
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
                    "multi_agent",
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
                betaKey: Some("openai-beta"),
            },
            values,
        )?
        .OpenEvents(self.client)
        .await
    }
    pub fn PrepareDelete(
        &self,
        responseId: &str,
        params: &GenBetaResponsesDeleteRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/responses/{response_id}",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[("beta", "true")],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: Some("openai-beta"),
            },
            values,
        )
    }
    pub async fn Delete(
        &self,
        responseId: &str,
        params: &GenBetaResponsesDeleteRequest,
    ) -> Result<(), Error> {
        self.PrepareDelete(responseId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        responseId: &str,
        params: &GenBetaResponsesRetrieveRequest,
    ) -> Result<IndexedRequest<GenBetaBetaResponse>, Error> {
        let values = serde_json::to_value(params)?;
        if values.get("stream").and_then(Value::as_bool) == Some(true) {
            return Err(Error::InvalidRequest("Use the streaming operation".into()));
        }
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/responses/{response_id}",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[("beta", "true")],
                bodyKeys: &[],
                queryKeys: &["include", "include_obfuscation", "starting_after", "stream"],
                betaKey: Some("openai-beta"),
            },
            values,
        )
    }
    pub async fn Retrieve(
        &self,
        responseId: &str,
        params: &GenBetaResponsesRetrieveRequest,
    ) -> Result<GenBetaBetaResponse, Error> {
        self.PrepareRetrieve(responseId, params)?
            .Send(self.client)
            .await
    }
    pub async fn RetrieveStream(
        &self,
        responseId: &str,
        params: &GenBetaResponsesRetrieveRequest,
    ) -> Result<SseStream, Error> {
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenBetaBetaResponse>(
            IndexedRoute {
                method: Method::GET,
                path: "/responses/{response_id}",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[("beta", "true")],
                bodyKeys: &[],
                queryKeys: &["include", "include_obfuscation", "starting_after", "stream"],
                betaKey: Some("openai-beta"),
            },
            values,
        )?
        .OpenEvents(self.client)
        .await
    }
}

impl<'a> GenBetaResponsesInputItemsResource<'a> {
    pub fn PrepareList(
        &self,
        responseId: &str,
        params: &GenBetaResponsesInputItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<Value, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/responses/{response_id}/input_items",
                pathArgs: &[("response_id", responseId)],
                fixedQuery: &[("beta", "true")],
                bodyKeys: &[],
                queryKeys: &["after", "include", "limit", "order"],
                betaKey: Some("openai-beta"),
            },
            values,
        )
    }
    pub async fn List(
        &self,
        responseId: &str,
        params: &GenBetaResponsesInputItemsListRequest,
    ) -> Result<IndexedPage<Value, false>, Error> {
        self.PrepareList(responseId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaResponsesInputTokensResource<'a> {
    pub fn PrepareCount(
        &self,
        params: &GenBetaResponsesInputTokensCountRequest,
    ) -> Result<IndexedRequest<GenBetaResponsesInputTokenCountResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/responses/input_tokens",
                pathArgs: &[],
                fixedQuery: &[("beta", "true")],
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
                betaKey: Some("openai-beta"),
            },
            values,
        )
    }
    pub async fn Count(
        &self,
        params: &GenBetaResponsesInputTokensCountRequest,
    ) -> Result<GenBetaResponsesInputTokenCountResponse, Error> {
        self.PrepareCount(params)?.Send(self.client).await
    }
}

impl<'a> GenCompletionsResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenCompletionsCreateRequest,
    ) -> Result<IndexedRequest<GenCompletion>, Error> {
        self.client
            .PrepareDeprecated("client.completions.create", || {
                let values = serde_json::to_value(params)?;
                if values.get("stream").and_then(Value::as_bool) == Some(true) {
                    return Err(Error::InvalidRequest("Use the streaming operation".into()));
                }
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/completions",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &[
                            "model",
                            "stream",
                            "prompt",
                            "best_of",
                            "echo",
                            "frequency_penalty",
                            "logit_bias",
                            "logprobs",
                            "max_tokens",
                            "n",
                            "presence_penalty",
                            "seed",
                            "stop",
                            "stream_options",
                            "suffix",
                            "temperature",
                            "top_p",
                            "user",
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
        params: &GenCompletionsCreateRequest,
    ) -> Result<GenCompletion, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub async fn CreateStream(
        &self,
        params: &GenCompletionsCreateRequest,
    ) -> Result<SseStream, Error> {
        self.client.ReportDeprecation("client.completions.create");
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenCompletion>(
            IndexedRoute {
                method: Method::POST,
                path: "/completions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "prompt",
                    "best_of",
                    "echo",
                    "frequency_penalty",
                    "logit_bias",
                    "logprobs",
                    "max_tokens",
                    "n",
                    "presence_penalty",
                    "seed",
                    "stop",
                    "stream_options",
                    "suffix",
                    "temperature",
                    "top_p",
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

impl<'a> GenConversationsResource<'a> {
    pub fn Items(&self) -> GenConversationsItemsResource<'a> {
        GenConversationsItemsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenConversationsCreateRequest,
    ) -> Result<IndexedRequest<GenConversationsConversation>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/conversations",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["items", "metadata", "safety_identifier"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenConversationsCreateRequest,
    ) -> Result<GenConversationsConversation, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        conversationId: &str,
    ) -> Result<IndexedRequest<GenConversationsConversationDeletedResource>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/conversations/{conversation_id}",
                pathArgs: &[("conversation_id", conversationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(
        &self,
        conversationId: &str,
    ) -> Result<GenConversationsConversationDeletedResource, Error> {
        self.PrepareDelete(conversationId)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        conversationId: &str,
    ) -> Result<IndexedRequest<GenConversationsConversation>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/conversations/{conversation_id}",
                pathArgs: &[("conversation_id", conversationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(
        &self,
        conversationId: &str,
    ) -> Result<GenConversationsConversation, Error> {
        self.PrepareRetrieve(conversationId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        conversationId: &str,
        params: &GenConversationsUpdateRequest,
    ) -> Result<IndexedRequest<GenConversationsConversation>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/conversations/{conversation_id}",
                pathArgs: &[("conversation_id", conversationId)],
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
        conversationId: &str,
        params: &GenConversationsUpdateRequest,
    ) -> Result<GenConversationsConversation, Error> {
        self.PrepareUpdate(conversationId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenConversationsItemsResource<'a> {
    pub fn PrepareCreate(
        &self,
        conversationId: &str,
        params: &GenConversationsItemsCreateRequest,
    ) -> Result<IndexedRequest<GenConversationsConversationItemList>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/conversations/{conversation_id}/items",
                pathArgs: &[("conversation_id", conversationId)],
                fixedQuery: &[],
                bodyKeys: &["items"],
                queryKeys: &["include"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        conversationId: &str,
        params: &GenConversationsItemsCreateRequest,
    ) -> Result<GenConversationsConversationItemList, Error> {
        self.PrepareCreate(conversationId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        conversationId: &str,
        itemId: &str,
    ) -> Result<IndexedRequest<GenConversationsConversation>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/conversations/{conversation_id}/items/{item_id}",
                pathArgs: &[("conversation_id", conversationId), ("item_id", itemId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(
        &self,
        conversationId: &str,
        itemId: &str,
    ) -> Result<GenConversationsConversation, Error> {
        self.PrepareDelete(conversationId, itemId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        conversationId: &str,
        params: &GenConversationsItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<Value, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/conversations/{conversation_id}/items",
                pathArgs: &[("conversation_id", conversationId)],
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
        conversationId: &str,
        params: &GenConversationsItemsListRequest,
    ) -> Result<IndexedPage<Value, true>, Error> {
        self.PrepareList(conversationId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        conversationId: &str,
        itemId: &str,
        params: &GenConversationsItemsRetrieveRequest,
    ) -> Result<IndexedRequest<Value>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/conversations/{conversation_id}/items/{item_id}",
                pathArgs: &[("conversation_id", conversationId), ("item_id", itemId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["include"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(
        &self,
        conversationId: &str,
        itemId: &str,
        params: &GenConversationsItemsRetrieveRequest,
    ) -> Result<Value, Error> {
        self.PrepareRetrieve(conversationId, itemId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenDecisionsResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenDecisionsCreateRequest,
    ) -> Result<IndexedRequest<GenDecision>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/decisions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "input",
                    "questions",
                    "prompt_cache_key",
                    "prompt_cache_options",
                    "safety_identifier",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(&self, params: &GenDecisionsCreateRequest) -> Result<GenDecision, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
}

impl<'a> GenEvalsResource<'a> {
    pub fn Runs(&self) -> GenEvalsRunsResource<'a> {
        GenEvalsRunsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenEvalsCreateRequest,
    ) -> Result<IndexedRequest<GenEvalCreateResponse>, Error> {
        self.client.PrepareDeprecated("client.evals.create", || {
            let values = serde_json::to_value(params)?;
            PrepareIndexed(
                IndexedRoute {
                    method: Method::POST,
                    path: "/evals",
                    pathArgs: &[],
                    fixedQuery: &[],
                    bodyKeys: &["data_source_config", "testing_criteria", "metadata", "name"],
                    queryKeys: &[],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn Create(
        &self,
        params: &GenEvalsCreateRequest,
    ) -> Result<GenEvalCreateResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        evalId: &str,
    ) -> Result<IndexedRequest<GenEvalDeleteResponse>, Error> {
        self.client.PrepareDeprecated("client.evals.delete", || {
            let values = serde_json::json!({});
            PrepareIndexed(
                IndexedRoute {
                    method: Method::DELETE,
                    path: "/evals/{eval_id}",
                    pathArgs: &[("eval_id", evalId)],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &[],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn Delete(&self, evalId: &str) -> Result<GenEvalDeleteResponse, Error> {
        self.PrepareDelete(evalId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenEvalsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenEvalListResponse, false>>, Error> {
        self.client.PrepareDeprecated("client.evals.list", || {
            let values = serde_json::to_value(params)?;
            PrepareIndexed(
                IndexedRoute {
                    method: Method::GET,
                    path: "/evals",
                    pathArgs: &[],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &["after", "limit", "order", "order_by"],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn List(
        &self,
        params: &GenEvalsListRequest,
    ) -> Result<IndexedPage<GenEvalListResponse, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        evalId: &str,
    ) -> Result<IndexedRequest<GenEvalRetrieveResponse>, Error> {
        self.client.PrepareDeprecated("client.evals.retrieve", || {
            let values = serde_json::json!({});
            PrepareIndexed(
                IndexedRoute {
                    method: Method::GET,
                    path: "/evals/{eval_id}",
                    pathArgs: &[("eval_id", evalId)],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &[],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn Retrieve(&self, evalId: &str) -> Result<GenEvalRetrieveResponse, Error> {
        self.PrepareRetrieve(evalId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        evalId: &str,
        params: &GenEvalsUpdateRequest,
    ) -> Result<IndexedRequest<GenEvalUpdateResponse>, Error> {
        self.client.PrepareDeprecated("client.evals.update", || {
            let values = serde_json::to_value(params)?;
            PrepareIndexed(
                IndexedRoute {
                    method: Method::POST,
                    path: "/evals/{eval_id}",
                    pathArgs: &[("eval_id", evalId)],
                    fixedQuery: &[],
                    bodyKeys: &["metadata", "name"],
                    queryKeys: &[],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn Update(
        &self,
        evalId: &str,
        params: &GenEvalsUpdateRequest,
    ) -> Result<GenEvalUpdateResponse, Error> {
        self.PrepareUpdate(evalId, params)?.Send(self.client).await
    }
}

impl<'a> GenEvalsRunsResource<'a> {
    pub fn OutputItems(&self) -> GenEvalsRunsOutputItemsResource<'a> {
        GenEvalsRunsOutputItemsResource {
            client: self.client,
        }
    }
    pub fn PrepareCancel(
        &self,
        evalId: &str,
        runId: &str,
    ) -> Result<IndexedRequest<GenEvalsRunCancelResponse>, Error> {
        self.client
            .PrepareDeprecated("client.evals.runs.cancel", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/evals/{eval_id}/runs/{run_id}/cancel",
                        pathArgs: &[("eval_id", evalId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Cancel(
        &self,
        evalId: &str,
        runId: &str,
    ) -> Result<GenEvalsRunCancelResponse, Error> {
        self.PrepareCancel(evalId, runId)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        evalId: &str,
        params: &GenEvalsRunsCreateRequest,
    ) -> Result<IndexedRequest<GenEvalsRunCreateResponse>, Error> {
        self.client
            .PrepareDeprecated("client.evals.runs.create", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/evals/{eval_id}/runs",
                        pathArgs: &[("eval_id", evalId)],
                        fixedQuery: &[],
                        bodyKeys: &["data_source", "metadata", "name"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Create(
        &self,
        evalId: &str,
        params: &GenEvalsRunsCreateRequest,
    ) -> Result<GenEvalsRunCreateResponse, Error> {
        self.PrepareCreate(evalId, params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        evalId: &str,
        runId: &str,
    ) -> Result<IndexedRequest<GenEvalsRunDeleteResponse>, Error> {
        self.client
            .PrepareDeprecated("client.evals.runs.delete", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::DELETE,
                        path: "/evals/{eval_id}/runs/{run_id}",
                        pathArgs: &[("eval_id", evalId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn Delete(
        &self,
        evalId: &str,
        runId: &str,
    ) -> Result<GenEvalsRunDeleteResponse, Error> {
        self.PrepareDelete(evalId, runId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        evalId: &str,
        params: &GenEvalsRunsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenEvalsRunListResponse, false>>, Error> {
        self.client.PrepareDeprecated("client.evals.runs.list", || {
            let values = serde_json::to_value(params)?;
            PrepareIndexed(
                IndexedRoute {
                    method: Method::GET,
                    path: "/evals/{eval_id}/runs",
                    pathArgs: &[("eval_id", evalId)],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &["after", "limit", "order", "status"],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn List(
        &self,
        evalId: &str,
        params: &GenEvalsRunsListRequest,
    ) -> Result<IndexedPage<GenEvalsRunListResponse, false>, Error> {
        self.PrepareList(evalId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        evalId: &str,
        runId: &str,
    ) -> Result<IndexedRequest<GenEvalsRunRetrieveResponse>, Error> {
        self.client
            .PrepareDeprecated("client.evals.runs.retrieve", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/evals/{eval_id}/runs/{run_id}",
                        pathArgs: &[("eval_id", evalId), ("run_id", runId)],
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
        evalId: &str,
        runId: &str,
    ) -> Result<GenEvalsRunRetrieveResponse, Error> {
        self.PrepareRetrieve(evalId, runId)?.Send(self.client).await
    }
}

impl<'a> GenEvalsRunsOutputItemsResource<'a> {
    pub fn PrepareList(
        &self,
        evalId: &str,
        runId: &str,
        params: &GenEvalsRunsOutputItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenEvalsRunsOutputItemListResponse, false>>, Error> {
        self.client
            .PrepareDeprecated("client.evals.runs.output_items.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/evals/{eval_id}/runs/{run_id}/output_items",
                        pathArgs: &[("eval_id", evalId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "limit", "order", "status"],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn List(
        &self,
        evalId: &str,
        runId: &str,
        params: &GenEvalsRunsOutputItemsListRequest,
    ) -> Result<IndexedPage<GenEvalsRunsOutputItemListResponse, false>, Error> {
        self.PrepareList(evalId, runId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        evalId: &str,
        runId: &str,
        outputItemId: &str,
    ) -> Result<IndexedRequest<GenEvalsRunsOutputItemRetrieveResponse>, Error> {
        self.client
            .PrepareDeprecated("client.evals.runs.output_items.retrieve", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/evals/{eval_id}/runs/{run_id}/output_items/{output_item_id}",
                        pathArgs: &[
                            ("eval_id", evalId),
                            ("run_id", runId),
                            ("output_item_id", outputItemId),
                        ],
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
        evalId: &str,
        runId: &str,
        outputItemId: &str,
    ) -> Result<GenEvalsRunsOutputItemRetrieveResponse, Error> {
        self.PrepareRetrieve(evalId, runId, outputItemId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenSafetyResource<'a> {
    pub fn Alerts(&self) -> GenSafetyAlertsResource<'a> {
        GenSafetyAlertsResource {
            client: self.client,
        }
    }
    pub fn Cases(&self) -> GenSafetyCasesResource<'a> {
        GenSafetyCasesResource {
            client: self.client,
        }
    }
}

impl<'a> GenSafetyAlertsResource<'a> {
    pub fn PrepareRetrieve(&self, id: &str) -> Result<IndexedRequest<GenSafetySafetyAlert>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/safety/alerts/{id}",
                pathArgs: &[("id", id)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, id: &str) -> Result<GenSafetySafetyAlert, Error> {
        self.PrepareRetrieve(id)?.Send(self.client).await
    }
}

impl<'a> GenSafetyCasesResource<'a> {
    pub fn PrepareRetrieve(&self, id: &str) -> Result<IndexedRequest<GenSafetySafetyCase>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/safety/cases/{id}",
                pathArgs: &[("id", id)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, id: &str) -> Result<GenSafetySafetyCase, Error> {
        self.PrepareRetrieve(id)?.Send(self.client).await
    }
}
