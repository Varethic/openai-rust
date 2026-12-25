// Deterministic source-derived bindings; see docs/ExtraRouteContracts.json.
use crate::IndexedRequestModule::{IndexedRoute, PrepareIndexed};
use crate::Models::Optional;
use crate::{
    Client, Error, IndexedNextPage, IndexedPage, IndexedRequest, RequiredNullable, SseStream,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentDeletedObjectLiteral {
    #[serde(rename = "agent.deleted")]
    AgentDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentObjectLiteral {
    #[serde(rename = "agent")]
    Agent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentReasoningEffortLiteral {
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
    #[serde(rename = "persistent")]
    Persistent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentReasoningParamEffortLiteral {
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
    #[serde(rename = "persistent")]
    Persistent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentReasoningParamSummaryLiteral {
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentReasoningSummaryLiteral {
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionAgentServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionDeletedObjectLiteral {
    #[serde(rename = "agent.session.deleted")]
    AgentSessionDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionExpirationAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionExpirationParamAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionObjectLiteral {
    #[serde(rename = "agent.session")]
    AgentSession,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionReviewLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto_review")]
    AutoReview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionStatusLiteral {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "requires_action")]
    RequiresAction,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "budget_reached")]
    BudgetReached,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentTextParamVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentTextVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnceTypeLiteral {
    #[serde(rename = "once")]
    Once,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodicTypeLiteral {
    #[serde(rename = "periodic")]
    Periodic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationDeletedObjectLiteral {
    #[serde(rename = "agent.automation.deleted")]
    AgentAutomationDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsAutomationInvocationObjectLiteral {
    #[serde(rename = "agent.automation.invocation")]
    AgentAutomationInvocation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsAutomationInvocationSkipReasonLiteral {
    #[serde(rename = "pending_delivery")]
    PendingDelivery,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsAutomationInvocationStatusLiteral {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "skipped")]
    Skipped,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsCreateRequestTypeLiteral {
    #[serde(rename = "periodic")]
    Periodic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsInvocationsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsCreateRequestServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentCreateParamsEnvironmentNetworkAccessLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "restricted")]
    Restricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentCreateParamsEnvironmentTypeLiteral {
    #[serde(rename = "openai_hosted")]
    OpenaiHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentInfoObjectLiteral {
    #[serde(rename = "agent.environment")]
    AgentEnvironment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentInfoStatusLiteral {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "ready")]
    Ready,
    #[serde(rename = "connected")]
    Connected,
    #[serde(rename = "disconnected")]
    Disconnected,
    #[serde(rename = "suspended")]
    Suspended,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentInfoTypeLiteral {
    #[serde(rename = "openai_hosted")]
    OpenaiHosted,
    #[serde(rename = "self_hosted")]
    SelfHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsEnvironmentFileObjectLiteral {
    #[serde(rename = "agent.environment.file")]
    AgentEnvironmentFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsEnvironmentTemplateDeletedObjectLiteral {
    #[serde(rename = "agent.environment.template.deleted")]
    AgentEnvironmentTemplateDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsEnvironmentTemplateNetworkAccessLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "restricted")]
    Restricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsEnvironmentTemplateObjectLiteral {
    #[serde(rename = "agent.environment.template")]
    AgentEnvironmentTemplate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileIDTypeLiteral {
    #[serde(rename = "file_id")]
    FileId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInlineTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsFilesCreateRequestTypeLiteral {
    #[serde(rename = "file_id")]
    FileId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsFilesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsListRequestTypeLiteral {
    #[serde(rename = "openai_hosted")]
    OpenaiHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsTemplateCreateParamsNetworkAccessLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "restricted")]
    Restricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsTemplateUpdateParamsNetworkAccessLiteral {
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "restricted")]
    Restricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsEnvironmentsTemplatesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsOneTimeAutomationObjectLiteral {
    #[serde(rename = "agent.automation")]
    AgentAutomation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsOneTimeAutomationPauseReasonLiteral {
    #[serde(rename = "target_session_failed")]
    TargetSessionFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsOneTimeAutomationStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsOneTimeAutomationTypeLiteral {
    #[serde(rename = "once")]
    Once,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsPeriodicAutomationObjectLiteral {
    #[serde(rename = "agent.automation")]
    AgentAutomation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsPeriodicAutomationPauseReasonLiteral {
    #[serde(rename = "target_session_failed")]
    TargetSessionFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsPeriodicAutomationStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "paused")]
    Paused,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsPeriodicAutomationTypeLiteral {
    #[serde(rename = "periodic")]
    Periodic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionCreateParamsAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionCreateParamsAgentObjectLiteral {
    #[serde(rename = "agent")]
    Agent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionCreateParamsAgentServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionCreateParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionUpdateParamsAccessProgramsCyberLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "daybreak_blue")]
    DaybreakBlue,
    #[serde(rename = "daybreak_red")]
    DaybreakRed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionUpdateParamsAgentReasoningEffortLiteral {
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
    #[serde(rename = "persistent")]
    Persistent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionUpdateParamsAgentServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionUpdateParamsPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsArtifactsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsCreateRequestReviewLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto_review")]
    AutoReview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsOutcomeEvaluationStatusLiteral {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "interrupted")]
    Interrupted,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsOutcomeEvaluationVerdictLiteral {
    #[serde(rename = "pass")]
    Pass,
    #[serde(rename = "needs_revision")]
    NeedsRevision,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsOutcomeEvaluationsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsSessionArtifactDeletedObjectLiteral {
    #[serde(rename = "agent.session.artifact.deleted")]
    AgentSessionArtifactDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsSessionArtifactObjectLiteral {
    #[serde(rename = "agent.session.artifact")]
    AgentSessionArtifact,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsSessionTraceObjectLiteral {
    #[serde(rename = "agent.session.trace")]
    AgentSessionTrace,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsSubagentsItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsSubagentsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsSubagentsTurnsItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsSubagentsTurnsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsTracesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsTurnObjectLiteral {
    #[serde(rename = "agent.session.turn")]
    AgentSessionTurn,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsTurnPromptCacheOptionsTtlLiteral {
    #[serde(rename = "30m")]
    Value30m,
    #[serde(rename = "12h")]
    Value12h,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsTurnStatusLiteral {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "waiting")]
    Waiting,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsTurnsItemsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsTurnsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsSessionsUpdateRequestReviewLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto_review")]
    AutoReview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsUpdateRequestServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultDeletedObjectLiteral {
    #[serde(rename = "vault.deleted")]
    VaultDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultObjectLiteral {
    #[serde(rename = "vault")]
    Vault,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialDeletedObjectLiteral {
    #[serde(rename = "vault.credential.deleted")]
    VaultCredentialDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialObjectLiteral {
    #[serde(rename = "vault.credential")]
    VaultCredential,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantDeletedObjectLiteral {
    #[serde(rename = "assistant.deleted")]
    AssistantDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantObjectLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantResponseFormatArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantsCreateRequestReasoningEffortValueLiteral {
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
pub enum GenBetaAssistantsCreateRequestResponseFormatArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantsUpdateRequestReasoningEffortValueLiteral {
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
pub enum GenBetaAssistantsUpdateRequestResponseFormatArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitThreadAssistantMessageItemObjectLiteral {
    #[serde(rename = "chatkit.thread_item")]
    ChatkitThreadItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitThreadAssistantMessageItemTypeLiteral {
    #[serde(rename = "chatkit.assistant_message")]
    ChatkitAssistantMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitThreadObjectLiteral {
    #[serde(rename = "chatkit.thread")]
    ChatkitThread,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitThreadUserMessageItemObjectLiteral {
    #[serde(rename = "chatkit.thread_item")]
    ChatkitThreadItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitThreadUserMessageItemTypeLiteral {
    #[serde(rename = "chatkit.user_message")]
    ChatkitUserMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitWidgetItemObjectLiteral {
    #[serde(rename = "chatkit.thread_item")]
    ChatkitThreadItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitWidgetItemTypeLiteral {
    #[serde(rename = "chatkit.widget")]
    ChatkitWidget,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatSessionExpiresAfterParamAnchorLiteral {
    #[serde(rename = "created_at")]
    CreatedAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatSessionObjectLiteral {
    #[serde(rename = "chatkit.session")]
    ChatkitSession,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatSessionStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallObjectLiteral {
    #[serde(rename = "chatkit.thread_item")]
    ChatkitThreadItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallTypeLiteral {
    #[serde(rename = "chatkit.client_tool_call")]
    ChatkitClientToolCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupObjectLiteral {
    #[serde(rename = "chatkit.thread_item")]
    ChatkitThreadItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupTypeLiteral {
    #[serde(rename = "chatkit.task_group")]
    ChatkitTaskGroup,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitTaskObjectLiteral {
    #[serde(rename = "chatkit.thread_item")]
    ChatkitThreadItem,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitTaskTaskTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
    #[serde(rename = "thought")]
    Thought,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatkitThreadItemListDataChatKitTaskTypeLiteral {
    #[serde(rename = "chatkit.task")]
    ChatkitTask,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitThreadDeleteResponseObjectLiteral {
    #[serde(rename = "chatkit.thread.deleted")]
    ChatkitThreadDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitThreadsListItemsRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitThreadsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedPluginParamTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedPluginTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaSessionTurnErrorCodeLiteral {
    #[serde(rename = "context_length_exceeded")]
    ContextLengthExceeded,
    #[serde(rename = "max_output_tokens")]
    MaxOutputTokens,
    #[serde(rename = "session_budget_exceeded")]
    SessionBudgetExceeded,
    #[serde(rename = "usage_limit_exceeded")]
    UsageLimitExceeded,
    #[serde(rename = "project_spend_limit_exceeded")]
    ProjectSpendLimitExceeded,
    #[serde(rename = "organization_spend_limit_exceeded")]
    OrganizationSpendLimitExceeded,
    #[serde(rename = "organization_usage_limit_exceeded")]
    OrganizationUsageLimitExceeded,
    #[serde(rename = "billing_not_active")]
    BillingNotActive,
    #[serde(rename = "credit_balance_exhausted")]
    CreditBalanceExhausted,
    #[serde(rename = "rate_limit_exceeded")]
    RateLimitExceeded,
    #[serde(rename = "flex_unavailable")]
    FlexUnavailable,
    #[serde(rename = "server_overloaded")]
    ServerOverloaded,
    #[serde(rename = "cyber_policy")]
    CyberPolicy,
    #[serde(rename = "misalignment_policy_violation")]
    MisalignmentPolicyViolation,
    #[serde(rename = "connection_failed")]
    ConnectionFailed,
    #[serde(rename = "server_error")]
    ServerError,
    #[serde(rename = "authentication_error")]
    AuthenticationError,
    #[serde(rename = "invalid_request")]
    InvalidRequest,
    #[serde(rename = "resource_not_found")]
    ResourceNotFound,
    #[serde(rename = "sandbox_error")]
    SandboxError,
    #[serde(rename = "executor_version_incompatible")]
    ExecutorVersionIncompatible,
    #[serde(rename = "active_turn_not_steerable")]
    ActiveTurnNotSteerable,
    #[serde(rename = "request_timeout")]
    RequestTimeout,
    #[serde(rename = "internal_error")]
    InternalError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaSubagentObjectLiteral {
    #[serde(rename = "agent.session.subagent")]
    AgentSessionSubagent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaSubagentStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "closed")]
    Closed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadCreateAndRunParamsTruncationStrategyTypeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "last_messages")]
    LastMessages,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadCreateParamsMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadDeletedObjectLiteral {
    #[serde(rename = "thread.deleted")]
    ThreadDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadObjectLiteral {
    #[serde(rename = "thread")]
    Thread,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsCreateAndRunRequestResponseFormatArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsCreateAndRunRequestToolChoiceArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessageDeletedObjectLiteral {
    #[serde(rename = "thread.message.deleted")]
    ThreadMessageDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessageIncompleteDetailsReasonLiteral {
    #[serde(rename = "content_filter")]
    ContentFilter,
    #[serde(rename = "max_tokens")]
    MaxTokens,
    #[serde(rename = "run_cancelled")]
    RunCancelled,
    #[serde(rename = "run_expired")]
    RunExpired,
    #[serde(rename = "run_failed")]
    RunFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessageObjectLiteral {
    #[serde(rename = "thread.message")]
    ThreadMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessagesCreateRequestRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessagesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunCreateParamsAdditionalMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunCreateParamsTruncationStrategyTypeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "last_messages")]
    LastMessages,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunIncompleteDetailsReasonLiteral {
    #[serde(rename = "max_completion_tokens")]
    MaxCompletionTokens,
    #[serde(rename = "max_prompt_tokens")]
    MaxPromptTokens,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunLastErrorCodeLiteral {
    #[serde(rename = "server_error")]
    ServerError,
    #[serde(rename = "rate_limit_exceeded")]
    RateLimitExceeded,
    #[serde(rename = "invalid_prompt")]
    InvalidPrompt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunObjectLiteral {
    #[serde(rename = "thread.run")]
    ThreadRun,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunRequiredActionTypeLiteral {
    #[serde(rename = "submit_tool_outputs")]
    SubmitToolOutputs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunResponseFormatArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunStatusLiteral {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "requires_action")]
    RequiresAction,
    #[serde(rename = "cancelling")]
    Cancelling,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "expired")]
    Expired,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunToolChoiceArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunTruncationStrategyTypeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "last_messages")]
    LastMessages,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsCreateRequestReasoningEffortValueLiteral {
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
pub enum GenBetaThreadsRunsCreateRequestResponseFormatArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsCreateRequestToolChoiceArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsRunStepLastErrorCodeLiteral {
    #[serde(rename = "server_error")]
    ServerError,
    #[serde(rename = "rate_limit_exceeded")]
    RateLimitExceeded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsRunStepObjectLiteral {
    #[serde(rename = "thread.run.step")]
    ThreadRunStep,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsRunStepStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "expired")]
    Expired,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsRunStepTypeLiteral {
    #[serde(rename = "message_creation")]
    MessageCreation,
    #[serde(rename = "tool_calls")]
    ToolCalls,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsStepsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainerCreateParamsExpiresAfterAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainerCreateResponseExpiresAfterAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainerCreateResponseMemoryLimitLiteral {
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
pub enum GenContainerCreateResponseNetworkPolicyTypeLiteral {
    #[serde(rename = "allowlist")]
    Allowlist,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainerListResponseExpiresAfterAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainerListResponseMemoryLimitLiteral {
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
pub enum GenContainerListResponseNetworkPolicyTypeLiteral {
    #[serde(rename = "allowlist")]
    Allowlist,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainerRetrieveResponseExpiresAfterAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainerRetrieveResponseMemoryLimitLiteral {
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
pub enum GenContainerRetrieveResponseNetworkPolicyTypeLiteral {
    #[serde(rename = "allowlist")]
    Allowlist,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainersCreateRequestMemoryLimitLiteral {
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
pub enum GenContainersFileListResponseObjectLiteral {
    #[serde(rename = "container.file")]
    ContainerFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainersFileRetrieveResponseObjectLiteral {
    #[serde(rename = "container.file")]
    ContainerFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainersFilesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenContainersListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenDeletedSkillObjectLiteral {
    #[serde(rename = "skill.deleted")]
    SkillDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveLiveCreateParamsTransportTypeLiteral {
    #[serde(rename = "webrtc")]
    Webrtc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveLiveCreateResponseTransportTypeLiteral {
    #[serde(rename = "webrtc")]
    Webrtc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveMediaSessionConfigParamWakePolicyTypeLiteral {
    #[serde(rename = "speech")]
    Speech,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveMediaSessionForkConfigParamDelegationTypeLiteral {
    #[serde(rename = "responses")]
    Responses,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionAcceptParamsSessionTypeLiteral {
    #[serde(rename = "live")]
    Live,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionForkParamsTransportTypeLiteral {
    #[serde(rename = "webrtc")]
    Webrtc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionForkResponseTransportTypeLiteral {
    #[serde(rename = "webrtc")]
    Webrtc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeCallsAcceptRequestIncludeItemLiteral {
    #[serde(rename = "item.input_audio_transcription.logprobs")]
    ItemInputAudioTranscriptionLogprobs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeCallsAcceptRequestMaxOutputTokensArm1Literal {
    #[serde(rename = "inf")]
    Inf,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeCallsAcceptRequestOutputModalitiesItemLiteral {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeCallsAcceptRequestTracingArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeCallsAcceptRequestTruncationArm0Literal {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeCallsAcceptRequestTypeLiteral {
    #[serde(rename = "realtime")]
    Realtime,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeClientSecretCreateParamsExpiresAfterAnchorLiteral {
    #[serde(rename = "created_at")]
    CreatedAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeRealtimeTranslationSessionTypeLiteral {
    #[serde(rename = "translation")]
    Translation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenRealtimeTranslationsClientSecretCreateParamsExpiresAfterAnchorLiteral {
    #[serde(rename = "created_at")]
    CreatedAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillObjectLiteral {
    #[serde(rename = "skill")]
    Skill,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillsDeletedSkillVersionObjectLiteral {
    #[serde(rename = "skill.version.deleted")]
    SkillVersionDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillsSkillVersionObjectLiteral {
    #[serde(rename = "skill.version")]
    SkillVersion,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenSkillsVersionsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVideoDeleteResponseObjectLiteral {
    #[serde(rename = "video.deleted")]
    VideoDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVideoObjectLiteral {
    #[serde(rename = "video")]
    Video,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVideoSizeLiteral {
    #[serde(rename = "720x1280")]
    Value720x1280,
    #[serde(rename = "1280x720")]
    Value1280x720,
    #[serde(rename = "1024x1792")]
    Value1024x1792,
    #[serde(rename = "1792x1024")]
    Value1792x1024,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVideoStatusLiteral {
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVideosListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksCreateRequestEventTypesItemLiteral {
    #[serde(rename = "health.alert.triggered")]
    HealthAlertTriggered,
    #[serde(rename = "health.alert.resolved")]
    HealthAlertResolved,
    #[serde(rename = "batch.completed")]
    BatchCompleted,
    #[serde(rename = "batch.failed")]
    BatchFailed,
    #[serde(rename = "batch.expired")]
    BatchExpired,
    #[serde(rename = "batch.cancelled")]
    BatchCancelled,
    #[serde(rename = "response.completed")]
    ResponseCompleted,
    #[serde(rename = "response.failed")]
    ResponseFailed,
    #[serde(rename = "response.cancelled")]
    ResponseCancelled,
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
    #[serde(rename = "eval.run.succeeded")]
    EvalRunSucceeded,
    #[serde(rename = "eval.run.failed")]
    EvalRunFailed,
    #[serde(rename = "eval.run.canceled")]
    EvalRunCanceled,
    #[serde(rename = "fine_tuning.job.succeeded")]
    FineTuningJobSucceeded,
    #[serde(rename = "fine_tuning.job.failed")]
    FineTuningJobFailed,
    #[serde(rename = "fine_tuning.job.cancelled")]
    FineTuningJobCancelled,
    #[serde(rename = "realtime.call.incoming")]
    RealtimeCallIncoming,
    #[serde(rename = "video.completed")]
    VideoCompleted,
    #[serde(rename = "video.failed")]
    VideoFailed,
    #[serde(rename = "agent.environment.ready")]
    AgentEnvironmentReady,
    #[serde(rename = "agent.environment.failed")]
    AgentEnvironmentFailed,
    #[serde(rename = "agent.environment.suspended")]
    AgentEnvironmentSuspended,
    #[serde(rename = "agent.environment.expired")]
    AgentEnvironmentExpired,
    #[serde(rename = "agent.session.created")]
    AgentSessionCreated,
    #[serde(rename = "agent.session.action_required")]
    AgentSessionActionRequired,
    #[serde(rename = "agent.session.in_progress")]
    AgentSessionInProgress,
    #[serde(rename = "agent.session.idle")]
    AgentSessionIdle,
    #[serde(rename = "agent.session.failed")]
    AgentSessionFailed,
    #[serde(rename = "safety.alert.created")]
    SafetyAlertCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksDeletedWebhookEndpointObjectLiteral {
    #[serde(rename = "webhook_endpoint.deleted")]
    WebhookEndpointDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksTestRequestEventTypeLiteral {
    #[serde(rename = "health.alert.triggered")]
    HealthAlertTriggered,
    #[serde(rename = "health.alert.resolved")]
    HealthAlertResolved,
    #[serde(rename = "batch.completed")]
    BatchCompleted,
    #[serde(rename = "batch.failed")]
    BatchFailed,
    #[serde(rename = "batch.expired")]
    BatchExpired,
    #[serde(rename = "batch.cancelled")]
    BatchCancelled,
    #[serde(rename = "response.completed")]
    ResponseCompleted,
    #[serde(rename = "response.failed")]
    ResponseFailed,
    #[serde(rename = "response.cancelled")]
    ResponseCancelled,
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
    #[serde(rename = "eval.run.succeeded")]
    EvalRunSucceeded,
    #[serde(rename = "eval.run.failed")]
    EvalRunFailed,
    #[serde(rename = "eval.run.canceled")]
    EvalRunCanceled,
    #[serde(rename = "fine_tuning.job.succeeded")]
    FineTuningJobSucceeded,
    #[serde(rename = "fine_tuning.job.failed")]
    FineTuningJobFailed,
    #[serde(rename = "fine_tuning.job.cancelled")]
    FineTuningJobCancelled,
    #[serde(rename = "realtime.call.incoming")]
    RealtimeCallIncoming,
    #[serde(rename = "video.completed")]
    VideoCompleted,
    #[serde(rename = "video.failed")]
    VideoFailed,
    #[serde(rename = "agent.environment.ready")]
    AgentEnvironmentReady,
    #[serde(rename = "agent.environment.failed")]
    AgentEnvironmentFailed,
    #[serde(rename = "agent.environment.suspended")]
    AgentEnvironmentSuspended,
    #[serde(rename = "agent.environment.expired")]
    AgentEnvironmentExpired,
    #[serde(rename = "agent.session.created")]
    AgentSessionCreated,
    #[serde(rename = "agent.session.action_required")]
    AgentSessionActionRequired,
    #[serde(rename = "agent.session.in_progress")]
    AgentSessionInProgress,
    #[serde(rename = "agent.session.idle")]
    AgentSessionIdle,
    #[serde(rename = "agent.session.failed")]
    AgentSessionFailed,
    #[serde(rename = "safety.alert.created")]
    SafetyAlertCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksUpdateRequestEventTypesItemLiteral {
    #[serde(rename = "health.alert.triggered")]
    HealthAlertTriggered,
    #[serde(rename = "health.alert.resolved")]
    HealthAlertResolved,
    #[serde(rename = "batch.completed")]
    BatchCompleted,
    #[serde(rename = "batch.failed")]
    BatchFailed,
    #[serde(rename = "batch.expired")]
    BatchExpired,
    #[serde(rename = "batch.cancelled")]
    BatchCancelled,
    #[serde(rename = "response.completed")]
    ResponseCompleted,
    #[serde(rename = "response.failed")]
    ResponseFailed,
    #[serde(rename = "response.cancelled")]
    ResponseCancelled,
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
    #[serde(rename = "eval.run.succeeded")]
    EvalRunSucceeded,
    #[serde(rename = "eval.run.failed")]
    EvalRunFailed,
    #[serde(rename = "eval.run.canceled")]
    EvalRunCanceled,
    #[serde(rename = "fine_tuning.job.succeeded")]
    FineTuningJobSucceeded,
    #[serde(rename = "fine_tuning.job.failed")]
    FineTuningJobFailed,
    #[serde(rename = "fine_tuning.job.cancelled")]
    FineTuningJobCancelled,
    #[serde(rename = "realtime.call.incoming")]
    RealtimeCallIncoming,
    #[serde(rename = "video.completed")]
    VideoCompleted,
    #[serde(rename = "video.failed")]
    VideoFailed,
    #[serde(rename = "agent.environment.ready")]
    AgentEnvironmentReady,
    #[serde(rename = "agent.environment.failed")]
    AgentEnvironmentFailed,
    #[serde(rename = "agent.environment.suspended")]
    AgentEnvironmentSuspended,
    #[serde(rename = "agent.environment.expired")]
    AgentEnvironmentExpired,
    #[serde(rename = "agent.session.created")]
    AgentSessionCreated,
    #[serde(rename = "agent.session.action_required")]
    AgentSessionActionRequired,
    #[serde(rename = "agent.session.in_progress")]
    AgentSessionInProgress,
    #[serde(rename = "agent.session.idle")]
    AgentSessionIdle,
    #[serde(rename = "agent.session.failed")]
    AgentSessionFailed,
    #[serde(rename = "safety.alert.created")]
    SafetyAlertCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksWebhookEndpointObjectLiteral {
    #[serde(rename = "webhook_endpoint")]
    WebhookEndpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksWebhookEndpointTestResultObjectLiteral {
    #[serde(rename = "webhook_endpoint.test")]
    WebhookEndpointTest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksWebhookEndpointWithSecretObjectLiteral {
    #[serde(rename = "webhook_endpoint")]
    WebhookEndpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksWebhookEventTypeListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAutomationRootUnion {
    Alternative1(Box<GenBetaAgentsPeriodicAutomation>),
    Alternative2(Box<GenBetaAgentsOneTimeAutomation>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaAgentSessionOutcomeInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaAgentsAutomationsCreateRequest {
    Periodic(Box<GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodic>),
    Once(Box<GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnce>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaAgentsEnvironmentsFilesCreateRequest {
    FileId(Box<GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileID>),
    Inline(Box<GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInline>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaAgentsSessionsCreateRequestInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenBetaThreadsMessagesCreateRequestContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenDataRootUnion {
    Alternative1(Box<GenBetaChatkitChatKitThreadUserMessageItem>),
    Alternative2(Box<GenBetaChatkitChatKitThreadAssistantMessageItem>),
    Alternative3(Box<GenBetaChatkitChatKitWidgetItem>),
    Alternative4(Box<GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCall>),
    Alternative5(Box<GenBetaChatkitChatkitThreadItemListDataChatKitTask>),
    Alternative6(Box<GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroup>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenRealtimeCallsAcceptRequestMaxOutputTokensUnion {
    Alternative1(i64),
    Alternative2(GenRealtimeCallsAcceptRequestMaxOutputTokensArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    pub metadata: BTreeMap<String, String>,
    pub model: String,
    #[serde(rename = "multi_agent")]
    pub multiAgent: Box<GenBetaMultiAgentConfig>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenBetaAgentObjectLiteral,
    pub reasoning: Box<GenBetaAgentReasoning>,
    #[serde(rename = "service_tier")]
    pub serviceTier: GenBetaAgentServiceTierLiteral,
    pub text: Box<GenBetaAgentText>,
    pub tools: Vec<Value>,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compaction: Optional<Box<GenBetaAgentCompaction>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "default_environment"
    )]
    pub defaultEnvironment: Optional<Option<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental: Optional<Box<GenBetaAgentExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentCompaction {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "async")]
    pub wireAsync: Option<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentCreateParamsCompaction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentCreateParamsExperimental {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "time_awareness"
    )]
    pub timeAwareness: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAgentDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentExperimental {
    #[serde(rename = "time_awareness")]
    pub timeAwareness: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaAgentReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenBetaAgentReasoningSummaryLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentReasoningParam {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaAgentReasoningParamEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenBetaAgentReasoningParamSummaryLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSession {
    pub id: String,
    pub agent: Box<GenBetaAgentSessionAgent>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub environment: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(rename = "last_active_at")]
    pub lastActiveAt: i64,
    pub metadata: BTreeMap<String, String>,
    pub object: GenBetaAgentSessionObjectLiteral,
    #[serde(rename = "required_actions")]
    pub requiredActions: Vec<Value>,
    #[serde(rename = "spend_control")]
    pub spendControl: Box<GenBetaAgentSessionSpendControl>,
    pub status: GenBetaAgentSessionStatusLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaTokenUsage>>,
    #[serde(rename = "vault_ids")]
    pub vaultIds: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenBetaAgentSessionExpiration>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub outcome: Optional<Box<GenBetaAgentSessionOutcome>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions: Optional<Box<GenBetaAgentSessionPromptCacheOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub review: Optional<GenBetaAgentSessionReviewLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionAgent {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    pub model: String,
    #[serde(rename = "multi_agent")]
    pub multiAgent: Box<GenBetaMultiAgentConfig>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub reasoning: Box<GenBetaAgentReasoning>,
    #[serde(rename = "service_tier")]
    pub serviceTier: GenBetaAgentSessionAgentServiceTierLiteral,
    pub text: Box<GenBetaAgentText>,
    pub tools: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compaction: Optional<Box<GenBetaAgentSessionAgentCompaction>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental: Optional<Box<GenBetaAgentSessionAgentExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionAgentCompaction {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "async")]
    pub wireAsync: Option<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionAgentExperimental {
    #[serde(rename = "time_awareness")]
    pub timeAwareness: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAgentSessionDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionExpiration {
    pub anchor: GenBetaAgentSessionExpirationAnchorLiteral,
    pub minutes: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionExpirationParam {
    pub anchor: GenBetaAgentSessionExpirationParamAnchorLiteral,
    pub minutes: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionOutcome {
    pub id: String,
    pub input: GenBetaAgentSessionOutcomeInputUnion,
    #[serde(rename = "max_iterations")]
    pub maxIterations: i64,
    pub model: String,
    #[serde(rename = "remaining_iterations")]
    pub remainingIterations: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionPromptCacheOptions {
    pub ttl: GenBetaAgentSessionPromptCacheOptionsTtlLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionSpendControl {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub consumed: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentText {
    pub format: Value,
    pub verbosity: GenBetaAgentTextVerbosityLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentTextParam {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenBetaAgentTextParamVerbosityLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentUpdateParamsCompaction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentUpdateParamsExperimental {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "time_awareness"
    )]
    pub timeAwareness: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnce {
    pub name: String,
    #[serde(rename = "run_at")]
    pub runAt: i64,
    pub target: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnceTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodic {
    pub expression: String,
    pub name: String,
    pub target: Value,
    pub timezone: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodicTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAgentsAutomationDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsAutomationInvocation {
    pub id: String,
    #[serde(rename = "automation_id")]
    pub automationId: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaAgentsAutomationsAutomationInvocationError>>,
    pub object: GenBetaAgentsAutomationsAutomationInvocationObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "scheduled_at"
    )]
    pub scheduledAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "session_id"
    )]
    pub sessionId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "skip_reason"
    )]
    pub skipReason: Optional<GenBetaAgentsAutomationsAutomationInvocationSkipReasonLiteral>,
    pub source: Value,
    pub status: GenBetaAgentsAutomationsAutomationInvocationStatusLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsAutomationInvocationError {
    pub code: String,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentCreateParamsEnvironment {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsEnvironmentCreateParamsEnvironmentTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "capability_directories"
    )]
    pub capabilityDirectories: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub desktop: Optional<Box<GenBetaAgentsEnvironmentCreateParamsEnvironmentDesktop>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub env: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "environment_template_id"
    )]
    pub environmentTemplateId: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub files: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub network: Optional<Box<GenBetaAgentsEnvironmentCreateParamsEnvironmentNetwork>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub packages: Optional<Box<GenBetaAgentsEnvironmentCreateParamsEnvironmentPackages>>,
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
pub struct GenBetaAgentsEnvironmentCreateParamsEnvironmentDesktop {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentCreateParamsEnvironmentNetwork {
    pub access: GenBetaAgentsEnvironmentCreateParamsEnvironmentNetworkAccessLiteral,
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
pub struct GenBetaAgentsEnvironmentCreateParamsEnvironmentPackages {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub npm: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub python: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub system: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentInfo {
    pub id: String,
    pub files: Vec<Value>,
    pub object: GenBetaAgentsEnvironmentInfoObjectLiteral,
    pub plugins: Vec<Box<GenBetaHostedPlugin>>,
    pub skills: Vec<Value>,
    pub status: GenBetaAgentsEnvironmentInfoStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsEnvironmentInfoTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsEnvironmentFile {
    #[serde(rename = "environment_id")]
    pub environmentId: String,
    pub object: GenBetaAgentsEnvironmentsEnvironmentFileObjectLiteral,
    pub path: String,
    #[serde(rename = "size_bytes")]
    pub sizeBytes: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsEnvironmentTemplate {
    pub id: String,
    #[serde(rename = "capability_directories")]
    pub capabilityDirectories: Vec<String>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub files: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub network: Box<GenBetaAgentsEnvironmentsEnvironmentTemplateNetwork>,
    pub object: GenBetaAgentsEnvironmentsEnvironmentTemplateObjectLiteral,
    pub packages: Box<GenBetaAgentsEnvironmentsEnvironmentTemplatePackages>,
    pub plugins: Vec<Box<GenBetaHostedPlugin>>,
    pub skills: Vec<Value>,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub desktop: Optional<Box<GenBetaAgentsEnvironmentsEnvironmentTemplateDesktop>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsEnvironmentTemplateDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAgentsEnvironmentsEnvironmentTemplateDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsEnvironmentTemplateDesktop {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsEnvironmentTemplateNetwork {
    pub access: GenBetaAgentsEnvironmentsEnvironmentTemplateNetworkAccessLiteral,
    #[serde(rename = "allowed_domains")]
    pub allowedDomains: Vec<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsEnvironmentTemplatePackages {
    pub npm: Vec<String>,
    pub python: Vec<String>,
    pub system: Vec<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileID {
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileIDTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInline {
    pub data: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInlineTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplateCreateParamsDesktop {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplateCreateParamsNetwork {
    pub access: GenBetaAgentsEnvironmentsTemplateCreateParamsNetworkAccessLiteral,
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
pub struct GenBetaAgentsEnvironmentsTemplateCreateParamsPackages {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub npm: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub python: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub system: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplateUpdateParamsDesktop {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplateUpdateParamsNetwork {
    pub access: GenBetaAgentsEnvironmentsTemplateUpdateParamsNetworkAccessLiteral,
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
pub struct GenBetaAgentsEnvironmentsTemplateUpdateParamsPackages {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub npm: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub python: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub system: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStore {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStoreDeleted {
    pub id: String,
    pub deleted: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStore {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresMemoryNote {
    pub id: String,
    pub content: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub path: String,
    pub revision: i64,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresMemoryNoteDeleted {
    pub id: String,
    pub deleted: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresMemoryNoteMetadata {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub path: String,
    pub revision: i64,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsOneTimeAutomation {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "created_by")]
    pub createdBy: Value,
    pub metadata: BTreeMap<String, String>,
    pub name: String,
    pub object: GenBetaAgentsOneTimeAutomationObjectLiteral,
    #[serde(rename = "run_at")]
    pub runAt: i64,
    pub status: GenBetaAgentsOneTimeAutomationStatusLiteral,
    pub target: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsOneTimeAutomationTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "pause_reason"
    )]
    pub pauseReason: Optional<GenBetaAgentsOneTimeAutomationPauseReasonLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsPeriodicAutomation {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "created_by")]
    pub createdBy: Value,
    pub expression: String,
    pub metadata: BTreeMap<String, String>,
    pub name: String,
    pub object: GenBetaAgentsPeriodicAutomationObjectLiteral,
    pub status: GenBetaAgentsPeriodicAutomationStatusLiteral,
    pub target: Value,
    pub timezone: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsPeriodicAutomationTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "pause_reason"
    )]
    pub pauseReason: Optional<GenBetaAgentsPeriodicAutomationPauseReasonLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionCreateParamsAccessPrograms {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cyber: Option<GenBetaAgentsSessionCreateParamsAccessProgramsCyberLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionCreateParamsAgent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compaction: Optional<Box<GenBetaAgentsSessionCreateParamsAgentCompaction>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "created_at"
    )]
    pub createdAt: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "default_environment"
    )]
    pub defaultEnvironment: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Box<GenBetaAgentsSessionCreateParamsAgentExperimental>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "multi_agent"
    )]
    pub multiAgent: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<GenBetaAgentsSessionCreateParamsAgentObjectLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaAgentReasoningParam>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenBetaAgentsSessionCreateParamsAgentServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaAgentTextParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "updated_at"
    )]
    pub updatedAt: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionCreateParamsAgentCompaction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionCreateParamsAgentExperimental {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "time_awareness"
    )]
    pub timeAwareness: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionCreateParamsPromptCacheOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenBetaAgentsSessionCreateParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionCreateParamsSpendControl {
    pub limit: RequiredNullable<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionCreateParamsStreamOptions {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_obfuscation"
    )]
    pub includeObfuscation: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionUpdateParamsAccessPrograms {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub cyber: Optional<GenBetaAgentsSessionUpdateParamsAccessProgramsCyberLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionUpdateParamsAgent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<Box<GenBetaAgentsSessionUpdateParamsAgentReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenBetaAgentsSessionUpdateParamsAgentServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionUpdateParamsAgentReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenBetaAgentsSessionUpdateParamsAgentReasoningEffortLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionUpdateParamsPromptCacheOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl: Option<GenBetaAgentsSessionUpdateParamsPromptCacheOptionsTtlLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionUpdateParamsSpendControl {
    pub limit: RequiredNullable<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsOutcomeEvaluation {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaAgentsSessionsOutcomeEvaluationError>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub feedback: Optional<String>,
    pub iteration: i64,
    #[serde(rename = "outcome_id")]
    pub outcomeId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub status: GenBetaAgentsSessionsOutcomeEvaluationStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaTokenUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verdict: Optional<GenBetaAgentsSessionsOutcomeEvaluationVerdictLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsOutcomeEvaluationError {
    pub code: String,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSessionArtifact {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "environment_id")]
    pub environmentId: String,
    pub object: GenBetaAgentsSessionsSessionArtifactObjectLiteral,
    pub path: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "size_bytes")]
    pub sizeBytes: i64,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSessionArtifactDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAgentsSessionsSessionArtifactDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSessionTrace {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenBetaAgentsSessionsSessionTraceObjectLiteral,
    pub otlp: BTreeMap<String, Value>,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsTurn {
    pub id: String,
    #[serde(rename = "agent_id")]
    pub agentId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completed_at"
    )]
    pub completedAt: Optional<i64>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaSessionTurnError>>,
    pub object: GenBetaAgentsSessionsTurnObjectLiteral,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "started_at"
    )]
    pub startedAt: Optional<i64>,
    pub status: GenBetaAgentsSessionsTurnStatusLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subagent_id"
    )]
    pub subagentId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaTokenUsage>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions: Optional<Box<GenBetaAgentsSessionsTurnPromptCacheOptions>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsTurnPromptCacheOptions {
    pub ttl: GenBetaAgentsSessionsTurnPromptCacheOptionsTtlLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVault {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub metadata: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenBetaAgentsVaultObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAgentsVaultDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredential {
    pub id: String,
    pub auth: Value,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    pub name: String,
    pub object: GenBetaAgentsVaultsCredentialObjectLiteral,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    #[serde(rename = "vault_id")]
    pub vaultId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAgentsVaultsCredentialDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistant {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenBetaAssistantObjectLiteral,
    pub tools: Vec<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaAssistantToolResources>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantCreateParamsToolResources {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Option<Box<GenBetaAssistantCreateParamsToolResourcesCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "file_search"
    )]
    pub fileSearch: Option<Box<GenBetaAssistantCreateParamsToolResourcesFileSearch>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantCreateParamsToolResourcesCodeInterpreter {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantCreateParamsToolResourcesFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_stores"
    )]
    pub vectorStores: Option<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaAssistantDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantToolResources {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Optional<Box<GenBetaAssistantToolResourcesCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_search"
    )]
    pub fileSearch: Optional<Box<GenBetaAssistantToolResourcesFileSearch>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantToolResourcesCodeInterpreter {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_ids"
    )]
    pub fileIds: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantToolResourcesFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantUpdateParamsToolResources {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Option<Box<GenBetaAssistantUpdateParamsToolResourcesCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "file_search"
    )]
    pub fileSearch: Option<Box<GenBetaAssistantUpdateParamsToolResourcesFileSearch>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantUpdateParamsToolResourcesCodeInterpreter {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantUpdateParamsToolResourcesFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatKitWorkflow {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "state_variables"
    )]
    pub stateVariables: Optional<BTreeMap<String, Value>>,
    pub tracing: Box<GenBetaChatkitWorkflowTracing>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatKitThread {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenBetaChatkitChatKitThreadObjectLiteral,
    pub status: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub title: Optional<String>,
    pub user: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatKitThreadAssistantMessageItem {
    pub id: String,
    pub content: Vec<Value>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenBetaChatkitChatKitThreadAssistantMessageItemObjectLiteral,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatKitThreadAssistantMessageItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatKitThreadUserMessageItem {
    pub id: String,
    pub attachments: Vec<Value>,
    pub content: Vec<Value>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "inference_options"
    )]
    pub inferenceOptions: Optional<Value>,
    pub object: GenBetaChatkitChatKitThreadUserMessageItemObjectLiteral,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatKitThreadUserMessageItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatKitWidgetItem {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenBetaChatkitChatKitWidgetItemObjectLiteral,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatKitWidgetItemTypeLiteral,
    pub widget: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSession {
    pub id: String,
    #[serde(rename = "chatkit_configuration")]
    pub chatkitConfiguration: Box<GenBetaChatkitChatSessionChatKitConfiguration>,
    #[serde(rename = "client_secret")]
    pub clientSecret: String,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    #[serde(rename = "max_requests_per_1_minute")]
    pub maxRequestsPer1Minute: i64,
    pub object: GenBetaChatkitChatSessionObjectLiteral,
    #[serde(rename = "rate_limits")]
    pub rateLimits: Box<GenBetaChatkitChatSessionRateLimits>,
    pub status: GenBetaChatkitChatSessionStatusLiteral,
    pub user: String,
    pub workflow: Box<GenBetaChatKitWorkflow>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionAutomaticThreadTitling {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionChatKitConfiguration {
    #[serde(rename = "automatic_thread_titling")]
    pub automaticThreadTitling: Box<GenBetaChatkitChatSessionAutomaticThreadTitling>,
    #[serde(rename = "file_upload")]
    pub fileUpload: Box<GenBetaChatkitChatSessionFileUpload>,
    pub history: Box<GenBetaChatkitChatSessionHistory>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionChatKitConfigurationParam {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "automatic_thread_titling"
    )]
    pub automaticThreadTitling:
        Option<Box<GenBetaChatkitChatSessionChatkitConfigurationParamAutomaticThreadTitling>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "file_upload"
    )]
    pub fileUpload: Option<Box<GenBetaChatkitChatSessionChatkitConfigurationParamFileUpload>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub history: Option<Box<GenBetaChatkitChatSessionChatkitConfigurationParamHistory>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionChatkitConfigurationParamAutomaticThreadTitling {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionChatkitConfigurationParamFileUpload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_file_size"
    )]
    pub maxFileSize: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "max_files")]
    pub maxFiles: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionChatkitConfigurationParamHistory {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "recent_threads"
    )]
    pub recentThreads: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionExpiresAfterParam {
    pub anchor: GenBetaChatkitChatSessionExpiresAfterParamAnchorLiteral,
    pub seconds: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionFileUpload {
    pub enabled: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_file_size"
    )]
    pub maxFileSize: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_files"
    )]
    pub maxFiles: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionHistory {
    pub enabled: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "recent_threads"
    )]
    pub recentThreads: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionRateLimits {
    #[serde(rename = "max_requests_per_1_minute")]
    pub maxRequestsPer1Minute: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionRateLimitsParam {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_requests_per_1_minute"
    )]
    pub maxRequestsPer1Minute: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionWorkflowParam {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "state_variables"
    )]
    pub stateVariables: Option<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracing: Option<Box<GenBetaChatkitChatSessionWorkflowParamTracing>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatSessionWorkflowParamTracing {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCall {
    pub id: String,
    pub arguments: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    pub status: GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallStatusLiteral,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatkitThreadItemListDataChatKitTask {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub heading: Optional<String>,
    pub object: GenBetaChatkitChatkitThreadItemListDataChatKitTaskObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<String>,
    #[serde(rename = "task_type")]
    pub taskType: GenBetaChatkitChatkitThreadItemListDataChatKitTaskTaskTypeLiteral,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatkitThreadItemListDataChatKitTaskTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroup {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupObjectLiteral,
    pub tasks: Vec<Value>,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitThreadDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaChatkitThreadDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitWorkflowTracing {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaHostedPlugin {
    pub description: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedPluginTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaHostedPluginParam {
    pub description: String,
    pub name: String,
    pub source: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedPluginParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaMultiAgentConfig {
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
pub struct GenBetaMultiAgentConfigParam {
    pub enabled: bool,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_concurrent_subagents"
    )]
    pub maxConcurrentSubagents: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaSessionTurnError {
    pub code: GenBetaSessionTurnErrorCodeLiteral,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaSetupCommandParam {
    pub command: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub cwd: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaSubagent {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "closed_at"
    )]
    pub closedAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenBetaSubagentObjectLiteral,
    #[serde(rename = "opened_at")]
    pub openedAt: i64,
    #[serde(rename = "parent_agent_id")]
    pub parentAgentId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub status: GenBetaSubagentStatusLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaTokenUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThread {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub object: GenBetaThreadObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaThreadToolResources>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateAndRunParamsThread {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaThreadCreateAndRunParamsThreadToolResources>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateAndRunParamsThreadToolResources {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "file_search"
    )]
    pub fileSearch: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateAndRunParamsToolResources {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Option<Box<GenBetaThreadCreateAndRunParamsToolResourcesCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "file_search"
    )]
    pub fileSearch: Option<Box<GenBetaThreadCreateAndRunParamsToolResourcesFileSearch>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateAndRunParamsToolResourcesCodeInterpreter {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateAndRunParamsToolResourcesFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateAndRunParamsTruncationStrategy {
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadCreateAndRunParamsTruncationStrategyTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_messages"
    )]
    pub lastMessages: Optional<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateParamsMessage {
    pub content: Value,
    pub role: GenBetaThreadCreateParamsMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attachments: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateParamsToolResources {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Option<Box<GenBetaThreadCreateParamsToolResourcesCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "file_search"
    )]
    pub fileSearch: Option<Box<GenBetaThreadCreateParamsToolResourcesFileSearch>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateParamsToolResourcesCodeInterpreter {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadCreateParamsToolResourcesFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_stores"
    )]
    pub vectorStores: Option<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaThreadDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadToolResources {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Optional<Box<GenBetaThreadToolResourcesCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_search"
    )]
    pub fileSearch: Optional<Box<GenBetaThreadToolResourcesFileSearch>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadToolResourcesCodeInterpreter {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_ids"
    )]
    pub fileIds: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadToolResourcesFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadUpdateParamsToolResources {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Option<Box<GenBetaThreadUpdateParamsToolResourcesCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "file_search"
    )]
    pub fileSearch: Option<Box<GenBetaThreadUpdateParamsToolResourcesFileSearch>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadUpdateParamsToolResourcesCodeInterpreter {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadUpdateParamsToolResourcesFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessage {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assistant_id"
    )]
    pub assistantId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attachments: Optional<Vec<Box<GenBetaThreadsMessageAttachment>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completed_at"
    )]
    pub completedAt: Optional<i64>,
    pub content: Vec<Value>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "incomplete_at"
    )]
    pub incompleteAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "incomplete_details"
    )]
    pub incompleteDetails: Optional<Box<GenBetaThreadsMessageIncompleteDetails>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub object: GenBetaThreadsMessageObjectLiteral,
    pub role: GenBetaThreadsMessageRoleLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "run_id"
    )]
    pub runId: Optional<String>,
    pub status: GenBetaThreadsMessageStatusLiteral,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessageAttachment {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessageCreateParamsAttachment {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_id")]
    pub fileId: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessageDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenBetaThreadsMessageDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessageIncompleteDetails {
    pub reason: GenBetaThreadsMessageIncompleteDetailsReasonLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRun {
    pub id: String,
    #[serde(rename = "assistant_id")]
    pub assistantId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cancelled_at"
    )]
    pub cancelledAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completed_at"
    )]
    pub completedAt: Optional<i64>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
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
        rename = "incomplete_details"
    )]
    pub incompleteDetails: Optional<Box<GenBetaThreadsRunIncompleteDetails>>,
    pub instructions: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_error"
    )]
    pub lastError: Optional<Box<GenBetaThreadsRunLastError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_completion_tokens"
    )]
    pub maxCompletionTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_prompt_tokens"
    )]
    pub maxPromptTokens: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub model: String,
    pub object: GenBetaThreadsRunObjectLiteral,
    #[serde(rename = "parallel_tool_calls")]
    pub parallelToolCalls: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "required_action"
    )]
    pub requiredAction: Optional<Box<GenBetaThreadsRunRequiredAction>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "started_at"
    )]
    pub startedAt: Optional<i64>,
    pub status: GenBetaThreadsRunStatusLiteral,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    pub tools: Vec<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "truncation_strategy"
    )]
    pub truncationStrategy: Optional<Box<GenBetaThreadsRunTruncationStrategy>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaThreadsRunUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunCreateParamsAdditionalMessage {
    pub content: Value,
    pub role: GenBetaThreadsRunCreateParamsAdditionalMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attachments: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunCreateParamsTruncationStrategy {
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunCreateParamsTruncationStrategyTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_messages"
    )]
    pub lastMessages: Optional<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunIncompleteDetails {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<GenBetaThreadsRunIncompleteDetailsReasonLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunLastError {
    pub code: GenBetaThreadsRunLastErrorCodeLiteral,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunRequiredAction {
    #[serde(rename = "submit_tool_outputs")]
    pub submitToolOutputs: Box<GenBetaThreadsRunRequiredActionSubmitToolOutputs>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunRequiredActionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunRequiredActionSubmitToolOutputs {
    #[serde(rename = "tool_calls")]
    pub toolCalls: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunSubmitToolOutputsParamsToolOutput {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "tool_call_id"
    )]
    pub toolCallId: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunTruncationStrategy {
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunTruncationStrategyTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_messages"
    )]
    pub lastMessages: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunUsage {
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsRunStep {
    pub id: String,
    #[serde(rename = "assistant_id")]
    pub assistantId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "cancelled_at"
    )]
    pub cancelledAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completed_at"
    )]
    pub completedAt: Optional<i64>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expired_at"
    )]
    pub expiredAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "failed_at"
    )]
    pub failedAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_error"
    )]
    pub lastError: Optional<Box<GenBetaThreadsRunsRunStepLastError>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    pub object: GenBetaThreadsRunsRunStepObjectLiteral,
    #[serde(rename = "run_id")]
    pub runId: String,
    pub status: GenBetaThreadsRunsRunStepStatusLiteral,
    #[serde(rename = "step_details")]
    pub stepDetails: Value,
    #[serde(rename = "thread_id")]
    pub threadId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsRunStepTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaThreadsRunsRunStepUsage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsRunStepLastError {
    pub code: GenBetaThreadsRunsRunStepLastErrorCodeLiteral,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsRunStepUsage {
    #[serde(rename = "completion_tokens")]
    pub completionTokens: i64,
    #[serde(rename = "prompt_tokens")]
    pub promptTokens: i64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaTokenUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: i64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: Box<GenBetaTokenUsageInputTokensDetails>,
    #[serde(rename = "output_tokens")]
    pub outputTokens: i64,
    #[serde(rename = "output_tokens_details")]
    pub outputTokensDetails: Box<GenBetaTokenUsageOutputTokensDetails>,
    #[serde(rename = "total_tokens")]
    pub totalTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaTokenUsageInputTokensDetails {
    #[serde(rename = "cached_tokens")]
    pub cachedTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaTokenUsageOutputTokensDetails {
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerCreateParamsExpiresAfter {
    pub anchor: GenContainerCreateParamsExpiresAfterAnchorLiteral,
    pub minutes: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerCreateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: String,
    pub status: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenContainerCreateResponseExpiresAfter>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_active_at"
    )]
    pub lastActiveAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "memory_limit"
    )]
    pub memoryLimit: Optional<GenContainerCreateResponseMemoryLimitLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "network_policy"
    )]
    pub networkPolicy: Optional<Box<GenContainerCreateResponseNetworkPolicy>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerCreateResponseExpiresAfter {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub anchor: Optional<GenContainerCreateResponseExpiresAfterAnchorLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub minutes: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerCreateResponseNetworkPolicy {
    #[serde(rename = "type")]
    pub wireType: GenContainerCreateResponseNetworkPolicyTypeLiteral,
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
pub struct GenContainerListResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: String,
    pub status: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenContainerListResponseExpiresAfter>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_active_at"
    )]
    pub lastActiveAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "memory_limit"
    )]
    pub memoryLimit: Optional<GenContainerListResponseMemoryLimitLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "network_policy"
    )]
    pub networkPolicy: Optional<Box<GenContainerListResponseNetworkPolicy>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerListResponseExpiresAfter {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub anchor: Optional<GenContainerListResponseExpiresAfterAnchorLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub minutes: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerListResponseNetworkPolicy {
    #[serde(rename = "type")]
    pub wireType: GenContainerListResponseNetworkPolicyTypeLiteral,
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
pub struct GenContainerRetrieveResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: String,
    pub status: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenContainerRetrieveResponseExpiresAfter>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_active_at"
    )]
    pub lastActiveAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "memory_limit"
    )]
    pub memoryLimit: Optional<GenContainerRetrieveResponseMemoryLimitLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "network_policy"
    )]
    pub networkPolicy: Optional<Box<GenContainerRetrieveResponseNetworkPolicy>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerRetrieveResponseExpiresAfter {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub anchor: Optional<GenContainerRetrieveResponseExpiresAfterAnchorLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub minutes: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainerRetrieveResponseNetworkPolicy {
    #[serde(rename = "type")]
    pub wireType: GenContainerRetrieveResponseNetworkPolicyTypeLiteral,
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
pub struct GenContainersFileListResponse {
    pub id: String,
    pub bytes: i64,
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenContainersFileListResponseObjectLiteral,
    pub path: String,
    pub source: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersFileRetrieveResponse {
    pub id: String,
    pub bytes: i64,
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenContainersFileRetrieveResponseObjectLiteral,
    pub path: String,
    pub source: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenDeletedSkill {
    pub id: String,
    pub deleted: bool,
    pub object: GenDeletedSkillObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveClientConfigParam {
    #[serde(rename = "data_channel")]
    pub dataChannel: Value,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveLiveCreateParamsTransport {
    pub sdp: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveLiveCreateParamsTransportTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveLiveCreateResponse {
    pub session: Box<GenLiveLiveCreateResponseSession>,
    pub transport: Box<GenLiveLiveCreateResponseTransport>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveLiveCreateResponseSession {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveLiveCreateResponseTransport {
    pub sdp: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveLiveCreateResponseTransportTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveMediaSessionConfigParam {
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<GenLiveMediaSessionConfigParamAudio>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<Box<GenLiveClientConfigParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delegation: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "idle_timeout_s"
    )]
    pub idleTimeoutS: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "speech_eagerness"
    )]
    pub speechEagerness: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggers: Option<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "wake_policy"
    )]
    pub wakePolicy: Option<Box<GenLiveMediaSessionConfigParamWakePolicy>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveMediaSessionConfigParamAudio {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveMediaSessionConfigParamWakePolicy {
    #[serde(rename = "type")]
    pub wireType: GenLiveMediaSessionConfigParamWakePolicyTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vad_threshold"
    )]
    pub vadThreshold: Option<f64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveMediaSessionForkConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<Box<GenLiveClientConfigParam>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delegation: Option<Box<GenLiveMediaSessionForkConfigParamDelegation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveMediaSessionForkConfigParamDelegation {
    #[serde(rename = "type")]
    pub wireType: GenLiveMediaSessionForkConfigParamDelegationTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "acknowledgement_delay_ms"
    )]
    pub acknowledgementDelayMs: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub responses: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionAcceptParamsSession {
    pub model: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionAcceptParamsSessionTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<GenLiveSessionAcceptParamsSessionAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delegation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "speech_eagerness"
    )]
    pub speechEagerness: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub triggers: Option<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionAcceptParamsSessionAudio {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionForkParamsTransport {
    pub sdp: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionForkParamsTransportTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionForkResponse {
    pub session: Box<GenLiveSessionForkResponseSession>,
    pub transport: Box<GenLiveSessionForkResponseTransport>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionForkResponseSession {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionForkResponseTransport {
    pub sdp: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionForkResponseTransportTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeClientSecretCreateParamsExpiresAfter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<GenRealtimeClientSecretCreateParamsExpiresAfterAnchorLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeClientSecretCreateResponse {
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub session: Value,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioConfigInputParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "noise_reduction"
    )]
    pub noiseReduction: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transcription: Option<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_detection"
    )]
    pub turnDetection: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioConfigOutputParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeAudioConfigParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Box<GenRealtimeRealtimeAudioConfigInputParam>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<Box<GenRealtimeRealtimeAudioConfigOutputParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeReasoningParam {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationClientSecretCreateResponse {
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub session: Box<GenRealtimeRealtimeTranslationSession>,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSession {
    pub id: String,
    pub audio: Box<GenRealtimeRealtimeTranslationSessionAudio>,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub model: String,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeRealtimeTranslationSessionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionAudio {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionCreateRequestParam {
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<GenRealtimeRealtimeTranslationSessionCreateRequestParamAudio>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeRealtimeTranslationSessionCreateRequestParamAudio {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeTranslationsClientSecretCreateParamsExpiresAfter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<GenRealtimeTranslationsClientSecretCreateParamsExpiresAfterAnchorLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<i64>,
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
pub struct GenSkillsDeletedSkillVersion {
    pub id: String,
    pub deleted: bool,
    pub object: GenSkillsDeletedSkillVersionObjectLiteral,
    pub version: String,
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
pub struct GenVideo {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "completed_at"
    )]
    pub completedAt: Optional<i64>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenVideoCreateError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    pub model: String,
    pub object: GenVideoObjectLiteral,
    pub progress: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "remixed_from_video_id"
    )]
    pub remixedFromVideoId: Optional<String>,
    pub seconds: Value,
    pub size: GenVideoSizeLiteral,
    pub status: GenVideoStatusLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideoCreateError {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub headers: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub misalignment: Optional<Box<GenVideoCreateErrorMisalignment>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideoCreateErrorMisalignment {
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
pub struct GenVideoDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenVideoDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideoGetCharacterResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksDeletedWebhookEndpoint {
    pub id: String,
    pub deleted: bool,
    pub object: GenWebhooksDeletedWebhookEndpointObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksWebhookEndpoint {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "event_types")]
    pub eventTypes: Vec<String>,
    pub name: String,
    pub object: GenWebhooksWebhookEndpointObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "signing_secret_hint"
    )]
    pub signingSecretHint: Optional<String>,
    pub url: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "updated_at"
    )]
    pub updatedAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksWebhookEndpointTestResult {
    #[serde(rename = "event_type")]
    pub eventType: String,
    pub object: GenWebhooksWebhookEndpointTestResultObjectLiteral,
    #[serde(rename = "status_code")]
    pub statusCode: i64,
    pub success: bool,
    #[serde(rename = "webhook_endpoint_id")]
    pub webhookEndpointId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksWebhookEndpointWithSecret {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "event_types")]
    pub eventTypes: Vec<String>,
    pub name: String,
    pub object: GenWebhooksWebhookEndpointWithSecretObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "signing_secret"
    )]
    pub signingSecret: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "signing_secret_hint"
    )]
    pub signingSecretHint: Optional<String>,
    pub url: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "updated_at"
    )]
    pub updatedAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksWebhookEventTypeList {
    pub data: Vec<String>,
    pub object: GenWebhooksWebhookEventTypeListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsInvocationsCreateRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsInvocationsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsAutomationsInvocationsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsInvocationsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsAutomationsListRequestOrderLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "session_id"
    )]
    pub sessionId: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsPauseRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsResumeRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "run_at")]
    pub runAt: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsCreateRequest {
    pub model: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenBetaAgentsCreateRequestServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compaction: Optional<Box<GenBetaAgentCreateParamsCompaction>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "default_environment"
    )]
    pub defaultEnvironment: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Box<GenBetaAgentCreateParamsExperimental>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "multi_agent"
    )]
    pub multiAgent: Optional<Box<GenBetaMultiAgentConfigParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaAgentReasoningParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaAgentTextParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsCreateRequest {
    pub environment: Box<GenBetaAgentsEnvironmentCreateParamsEnvironment>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vault_ids"
    )]
    pub vaultIds: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "idempotency_key"
    )]
    pub idempotencyKey: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsFilesListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsEnvironmentsFilesListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub path: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsEnvironmentsListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub wireType: Option<GenBetaAgentsEnvironmentsListRequestTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplatesCreateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "capability_directories"
    )]
    pub capabilityDirectories: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub desktop: Optional<Box<GenBetaAgentsEnvironmentsTemplateCreateParamsDesktop>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub env: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub files: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub network: Optional<Box<GenBetaAgentsEnvironmentsTemplateCreateParamsNetwork>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub packages: Optional<Box<GenBetaAgentsEnvironmentsTemplateCreateParamsPackages>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub plugins: Optional<Vec<Box<GenBetaHostedPluginParam>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "setup_commands"
    )]
    pub setupCommands: Optional<Vec<Box<GenBetaSetupCommandParam>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplatesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplatesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsEnvironmentsTemplatesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplatesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsEnvironmentsTemplatesUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "capability_directories"
    )]
    pub capabilityDirectories: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub desktop: Optional<Box<GenBetaAgentsEnvironmentsTemplateUpdateParamsDesktop>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub env: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub files: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub network: Optional<Box<GenBetaAgentsEnvironmentsTemplateUpdateParamsNetwork>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub packages: Optional<Box<GenBetaAgentsEnvironmentsTemplateUpdateParamsPackages>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub plugins: Optional<Vec<Box<GenBetaHostedPluginParam>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "setup_commands"
    )]
    pub setupCommands: Optional<Vec<Box<GenBetaSetupCommandParam>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStoresCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStoresDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStoresListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub page: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStoresRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStoresSessionsListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub page: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsHistoryStoresUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub page: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresNotesCreateRequest {
    pub content: String,
    pub path: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresNotesDeleteRequest {
    #[serde(rename = "expected_revision")]
    pub expectedRevision: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresNotesListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub after: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresNotesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresNotesUpdateRequest {
    pub content: String,
    #[serde(rename = "expected_revision")]
    pub expectedRevision: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsMemoryStoresUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsArtifactsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsArtifactsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "environment_id"
    )]
    pub environmentId: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsArtifactsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsArtifactsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "access_programs"
    )]
    pub accessPrograms: Option<Box<GenBetaAgentsSessionCreateParamsAccessPrograms>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Box<GenBetaAgentsSessionCreateParamsAgent>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "agent_id")]
    pub agentId: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub events: Optional<Vec<Value>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenBetaAgentSessionExpirationParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<GenBetaAgentsSessionsCreateRequestInputUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions: Optional<Box<GenBetaAgentsSessionCreateParamsPromptCacheOptions>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<GenBetaAgentsSessionsCreateRequestReviewLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_control"
    )]
    pub spendControl: Optional<Box<GenBetaAgentsSessionCreateParamsSpendControl>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "stream_options"
    )]
    pub streamOptions: Option<Box<GenBetaAgentsSessionCreateParamsStreamOptions>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vault_ids"
    )]
    pub vaultIds: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsEventsCreateRequest {
    pub events: Vec<Value>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "idempotency_key"
    )]
    pub idempotencyKey: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsItemsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "agent_id")]
    pub agentId: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "fleet_id")]
    pub fleetId: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsOutcomeEvaluationsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsOutcomeEvaluationsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsOutcomeEvaluationsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSubagentsItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsSubagentsItemsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSubagentsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsSubagentsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSubagentsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSubagentsTurnsItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsSubagentsTurnsItemsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSubagentsTurnsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsSubagentsTurnsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsSubagentsTurnsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsTracesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsTracesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsTurnsItemsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsTurnsItemsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsTurnsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsSessionsTurnsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsTurnsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsSessionsUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "access_programs"
    )]
    pub accessPrograms: Optional<Box<GenBetaAgentsSessionUpdateParamsAccessPrograms>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<Box<GenBetaAgentsSessionUpdateParamsAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_after"
    )]
    pub expiresAfter: Optional<Box<GenBetaAgentSessionExpirationParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "prompt_cache_options"
    )]
    pub promptCacheOptions: Optional<Box<GenBetaAgentsSessionUpdateParamsPromptCacheOptions>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<GenBetaAgentsSessionsUpdateRequestReviewLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_control"
    )]
    pub spendControl: Optional<Box<GenBetaAgentsSessionUpdateParamsSpendControl>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vault_ids"
    )]
    pub vaultIds: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenBetaAgentsUpdateRequestServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compaction: Optional<Box<GenBetaAgentUpdateParamsCompaction>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "default_environment"
    )]
    pub defaultEnvironment: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Box<GenBetaAgentUpdateParamsExperimental>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "multi_agent"
    )]
    pub multiAgent: Optional<Box<GenBetaMultiAgentConfigParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenBetaAgentReasoningParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaAgentTextParam>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCreateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialsCreateRequest {
    pub auth: Value,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsVaultsCredentialsListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialsUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auth: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAgentsVaultsListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantsCreateRequest {
    pub model: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort:
        Optional<Option<GenBetaAssistantsCreateRequestReasoningEffortValueLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaAssistantCreateParamsToolResources>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaAssistantsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantsUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort:
        Optional<Option<GenBetaAssistantsUpdateRequestReasoningEffortValueLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaAssistantUpdateParamsToolResources>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitSessionsCancelRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitSessionsCreateRequest {
    pub user: String,
    pub workflow: Box<GenBetaChatkitChatSessionWorkflowParam>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "chatkit_configuration"
    )]
    pub chatkitConfiguration: Option<Box<GenBetaChatkitChatSessionChatKitConfigurationParam>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_after"
    )]
    pub expiresAfter: Option<Box<GenBetaChatkitChatSessionExpiresAfterParam>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "rate_limits"
    )]
    pub rateLimits: Option<Box<GenBetaChatkitChatSessionRateLimitsParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitThreadsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitThreadsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaChatkitThreadsListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitThreadsListItemsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaChatkitThreadsListItemsRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitThreadsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsCreateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub messages: Option<Vec<Box<GenBetaThreadCreateParamsMessage>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaThreadCreateParamsToolResources>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsCreateAndRunRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    #[serde(rename = "assistant_id")]
    pub assistantId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_completion_tokens"
    )]
    pub maxCompletionTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_prompt_tokens"
    )]
    pub maxPromptTokens: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thread: Option<Box<GenBetaThreadCreateAndRunParamsThread>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaThreadCreateAndRunParamsToolResources>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "truncation_strategy"
    )]
    pub truncationStrategy: Optional<Box<GenBetaThreadCreateAndRunParamsTruncationStrategy>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessagesCreateRequest {
    pub content: GenBetaThreadsMessagesCreateRequestContentUnion,
    pub role: GenBetaThreadsMessagesCreateRequestRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attachments: Optional<Vec<Box<GenBetaThreadsMessageCreateParamsAttachment>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessagesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessagesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaThreadsMessagesListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "run_id")]
    pub runId: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessagesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessagesUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCancelRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCreateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    #[serde(rename = "assistant_id")]
    pub assistantId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "additional_instructions"
    )]
    pub additionalInstructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "additional_messages"
    )]
    pub additionalMessages: Optional<Vec<Box<GenBetaThreadsRunCreateParamsAdditionalMessage>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_completion_tokens"
    )]
    pub maxCompletionTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_prompt_tokens"
    )]
    pub maxPromptTokens: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort:
        Optional<Option<GenBetaThreadsRunsCreateRequestReasoningEffortValueLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "truncation_strategy"
    )]
    pub truncationStrategy: Optional<Box<GenBetaThreadsRunCreateParamsTruncationStrategy>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaThreadsRunsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsStepsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenBetaThreadsRunsStepsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsStepsRetrieveRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsSubmitToolOutputsRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub stream: Optional<bool>,
    #[serde(rename = "tool_outputs")]
    pub toolOutputs: Vec<Box<GenBetaThreadsRunSubmitToolOutputsParamsToolOutput>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_resources"
    )]
    pub toolResources: Optional<Box<GenBetaThreadUpdateParamsToolResources>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersCreateRequest {
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_after"
    )]
    pub expiresAfter: Option<Box<GenContainerCreateParamsExpiresAfter>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_ids")]
    pub fileIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "memory_limit"
    )]
    pub memoryLimit: Option<GenContainersCreateRequestMemoryLimitLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "network_policy"
    )]
    pub networkPolicy: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersFilesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersFilesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenContainersFilesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersFilesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenContainersListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenContainersRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveCreateRequest {
    pub session: Box<GenLiveMediaSessionConfigParam>,
    pub transport: Box<GenLiveLiveCreateParamsTransport>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionsAcceptRequest {
    pub session: Box<GenLiveSessionAcceptParamsSession>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionsForkRequest {
    pub transport: Box<GenLiveSessionForkParamsTransport>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<Box<GenLiveMediaSessionForkConfigParam>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionsHangupRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionsReferRequest {
    #[serde(rename = "target_uri")]
    pub targetUri: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionsRejectRequest {
    #[serde(rename = "status_code")]
    pub statusCode: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeCallsAcceptRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(rename = "type")]
    pub wireType: GenRealtimeCallsAcceptRequestTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<GenRealtimeRealtimeAudioConfigParam>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<GenRealtimeCallsAcceptRequestIncludeItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Option<GenRealtimeCallsAcceptRequestMaxOutputTokensUnion>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "output_modalities"
    )]
    pub outputModalities: Option<Vec<GenRealtimeCallsAcceptRequestOutputModalitiesItemLiteral>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Option<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Box<GenResponsesResponsePromptParam>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<Box<GenRealtimeRealtimeReasoningParam>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "tool_choice"
    )]
    pub toolChoice: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tracing: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncation: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeCallsHangupRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeCallsReferRequest {
    #[serde(rename = "target_uri")]
    pub targetUri: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeCallsRejectRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "status_code"
    )]
    pub statusCode: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeClientSecretsCreateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_after"
    )]
    pub expiresAfter: Option<Box<GenRealtimeClientSecretCreateParamsExpiresAfter>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenRealtimeTranslationsClientSecretsCreateRequest {
    pub session: Box<GenRealtimeRealtimeTranslationSessionCreateRequestParam>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_after"
    )]
    pub expiresAfter: Option<Box<GenRealtimeTranslationsClientSecretCreateParamsExpiresAfter>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenSkillsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsUpdateRequest {
    #[serde(rename = "default_version")]
    pub defaultVersion: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsVersionsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsVersionsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenSkillsVersionsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSkillsVersionsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideosDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideosGetCharacterRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideosListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenVideosListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideosRemixRequest {
    pub prompt: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVideosRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksCreateRequest {
    #[serde(rename = "event_types")]
    pub eventTypes: Vec<GenWebhooksCreateRequestEventTypesItemLiteral>,
    pub name: String,
    pub url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksEventTypesListRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub after: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksRotateSecretRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "keep_old_secret_active_for_24_hours"
    )]
    pub keepOldSecretActiveFor24Hours: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksTestRequest {
    #[serde(rename = "event_type")]
    pub eventType: GenWebhooksTestRequestEventTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "event_types"
    )]
    pub eventTypes: Option<Vec<GenWebhooksUpdateRequestEventTypesItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

use crate::IndexedResources::GenBetaResource;
pub struct GenBetaAgentsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsAutomationsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsAutomationsInvocationsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsEnvironmentsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsEnvironmentsFilesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsEnvironmentsTemplatesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsHistoryStoresResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsHistoryStoresSessionsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsMemoryStoresResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsMemoryStoresNotesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsArtifactsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsEventsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsItemsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsOutcomeEvaluationsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsSubagentsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsSubagentsItemsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsSubagentsTurnsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsSubagentsTurnsItemsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsTracesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsTurnsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsSessionsTurnsItemsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsVaultsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAgentsVaultsCredentialsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaAssistantsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaChatkitResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaChatkitSessionsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaChatkitThreadsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaThreadsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaThreadsMessagesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaThreadsRunsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenBetaThreadsRunsStepsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenContainersResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenContainersFilesResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenLiveResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenLiveSessionsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenRealtimeResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenRealtimeCallsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenRealtimeClientSecretsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenRealtimeTranslationsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenRealtimeTranslationsClientSecretsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenSkillsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenSkillsVersionsResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenVideosResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenWebhooksResource<'a> {
    pub(crate) client: &'a Client,
}
pub struct GenWebhooksEventTypesResource<'a> {
    pub(crate) client: &'a Client,
}
impl Client {
    pub fn Containers(&self) -> GenContainersResource<'_> {
        GenContainersResource { client: self }
    }
    pub fn Live(&self) -> GenLiveResource<'_> {
        GenLiveResource { client: self }
    }
    pub fn Realtime(&self) -> GenRealtimeResource<'_> {
        GenRealtimeResource { client: self }
    }
    pub fn Skills(&self) -> GenSkillsResource<'_> {
        GenSkillsResource { client: self }
    }
    pub fn Videos(&self) -> GenVideosResource<'_> {
        GenVideosResource { client: self }
    }
    pub fn Webhooks(&self) -> GenWebhooksResource<'_> {
        GenWebhooksResource { client: self }
    }
}

impl<'a> GenBetaResource<'a> {
    pub fn Agents(&self) -> GenBetaAgentsResource<'a> {
        GenBetaAgentsResource {
            client: self.client,
        }
    }
    pub fn Assistants(&self) -> GenBetaAssistantsResource<'a> {
        GenBetaAssistantsResource {
            client: self.client,
        }
    }
    pub fn Chatkit(&self) -> GenBetaChatkitResource<'a> {
        GenBetaChatkitResource {
            client: self.client,
        }
    }
    pub fn Threads(&self) -> GenBetaThreadsResource<'a> {
        GenBetaThreadsResource {
            client: self.client,
        }
    }
}

impl<'a> GenBetaAgentsResource<'a> {
    pub fn Automations(&self) -> GenBetaAgentsAutomationsResource<'a> {
        GenBetaAgentsAutomationsResource {
            client: self.client,
        }
    }
    pub fn Environments(&self) -> GenBetaAgentsEnvironmentsResource<'a> {
        GenBetaAgentsEnvironmentsResource {
            client: self.client,
        }
    }
    pub fn HistoryStores(&self) -> GenBetaAgentsHistoryStoresResource<'a> {
        GenBetaAgentsHistoryStoresResource {
            client: self.client,
        }
    }
    pub fn MemoryStores(&self) -> GenBetaAgentsMemoryStoresResource<'a> {
        GenBetaAgentsMemoryStoresResource {
            client: self.client,
        }
    }
    pub fn Sessions(&self) -> GenBetaAgentsSessionsResource<'a> {
        GenBetaAgentsSessionsResource {
            client: self.client,
        }
    }
    pub fn Vaults(&self) -> GenBetaAgentsVaultsResource<'a> {
        GenBetaAgentsVaultsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgent>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "service_tier",
                    "compaction",
                    "default_environment",
                    "experimental",
                    "instructions",
                    "metadata",
                    "multi_agent",
                    "name",
                    "reasoning",
                    "text",
                    "tools",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(&self, params: &GenBetaAgentsCreateRequest) -> Result<GenBetaAgent, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        agentId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/agents/{agent_id}",
                pathArgs: &[("agent_id", agentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(&self, agentId: &str) -> Result<GenBetaAgentDeleted, Error> {
        self.PrepareDelete(agentId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgent, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsListRequest,
    ) -> Result<IndexedPage<GenBetaAgent, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(&self, agentId: &str) -> Result<IndexedRequest<GenBetaAgent>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/{agent_id}",
                pathArgs: &[("agent_id", agentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(&self, agentId: &str) -> Result<GenBetaAgent, Error> {
        self.PrepareRetrieve(agentId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        agentId: &str,
        params: &GenBetaAgentsUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgent>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/{agent_id}",
                pathArgs: &[("agent_id", agentId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "service_tier",
                    "compaction",
                    "default_environment",
                    "experimental",
                    "instructions",
                    "metadata",
                    "multi_agent",
                    "name",
                    "reasoning",
                    "text",
                    "tools",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        agentId: &str,
        params: &GenBetaAgentsUpdateRequest,
    ) -> Result<GenBetaAgent, Error> {
        self.PrepareUpdate(agentId, params)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsAutomationsResource<'a> {
    pub fn Invocations(&self) -> GenBetaAgentsAutomationsInvocationsResource<'a> {
        GenBetaAgentsAutomationsInvocationsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsAutomationsCreateRequest,
    ) -> Result<IndexedRequest<GenAutomationRootUnion>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/automations",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "expression",
                    "name",
                    "target",
                    "timezone",
                    "type",
                    "metadata",
                    "run_at",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        params: &GenBetaAgentsAutomationsCreateRequest,
    ) -> Result<GenAutomationRootUnion, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        automationId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsAutomationDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/agents/automations/{automation_id}",
                pathArgs: &[("automation_id", automationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(
        &self,
        automationId: &str,
    ) -> Result<GenBetaAgentsAutomationDeleted, Error> {
        self.PrepareDelete(automationId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsAutomationsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAutomationRootUnion, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/automations",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order", "session_id"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsAutomationsListRequest,
    ) -> Result<IndexedPage<GenAutomationRootUnion, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PreparePause(
        &self,
        automationId: &str,
    ) -> Result<IndexedRequest<GenAutomationRootUnion>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/automations/{automation_id}/pause",
                pathArgs: &[("automation_id", automationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Pause(&self, automationId: &str) -> Result<GenAutomationRootUnion, Error> {
        self.PreparePause(automationId)?.Send(self.client).await
    }
    pub fn PrepareResume(
        &self,
        automationId: &str,
    ) -> Result<IndexedRequest<GenAutomationRootUnion>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/automations/{automation_id}/resume",
                pathArgs: &[("automation_id", automationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Resume(&self, automationId: &str) -> Result<GenAutomationRootUnion, Error> {
        self.PrepareResume(automationId)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        automationId: &str,
    ) -> Result<IndexedRequest<GenAutomationRootUnion>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/automations/{automation_id}",
                pathArgs: &[("automation_id", automationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(&self, automationId: &str) -> Result<GenAutomationRootUnion, Error> {
        self.PrepareRetrieve(automationId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        automationId: &str,
        params: &GenBetaAgentsAutomationsUpdateRequest,
    ) -> Result<IndexedRequest<GenAutomationRootUnion>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/automations/{automation_id}",
                pathArgs: &[("automation_id", automationId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "expression",
                    "metadata",
                    "name",
                    "run_at",
                    "target",
                    "timezone",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        automationId: &str,
        params: &GenBetaAgentsAutomationsUpdateRequest,
    ) -> Result<GenAutomationRootUnion, Error> {
        self.PrepareUpdate(automationId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsAutomationsInvocationsResource<'a> {
    pub fn PrepareCreate(
        &self,
        automationId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsAutomationsAutomationInvocation>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/automations/{automation_id}/invocations",
                pathArgs: &[("automation_id", automationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        automationId: &str,
    ) -> Result<GenBetaAgentsAutomationsAutomationInvocation, Error> {
        self.PrepareCreate(automationId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        automationId: &str,
        params: &GenBetaAgentsAutomationsInvocationsListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenBetaAgentsAutomationsAutomationInvocation, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/automations/{automation_id}/invocations",
                pathArgs: &[("automation_id", automationId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        automationId: &str,
        params: &GenBetaAgentsAutomationsInvocationsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsAutomationsAutomationInvocation, false>, Error> {
        self.PrepareList(automationId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        automationId: &str,
        invocationId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsAutomationsAutomationInvocation>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/automations/{automation_id}/invocations/{invocation_id}",
                pathArgs: &[
                    ("automation_id", automationId),
                    ("invocation_id", invocationId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        automationId: &str,
        invocationId: &str,
    ) -> Result<GenBetaAgentsAutomationsAutomationInvocation, Error> {
        self.PrepareRetrieve(automationId, invocationId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsEnvironmentsResource<'a> {
    pub fn Files(&self) -> GenBetaAgentsEnvironmentsFilesResource<'a> {
        GenBetaAgentsEnvironmentsFilesResource {
            client: self.client,
        }
    }
    pub fn Templates(&self) -> GenBetaAgentsEnvironmentsTemplatesResource<'a> {
        GenBetaAgentsEnvironmentsTemplatesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsEnvironmentsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsEnvironmentInfo>, Error> {
        let mut values = serde_json::to_value(params)?;
        let idempotency = values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected parameters".into()))?
            .remove("idempotency_key")
            .map(serde_json::from_value::<Option<String>>)
            .transpose()?
            .flatten();
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/environments",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["environment", "vault_ids"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
        .and_then(|plan| plan.PinnedIdempotency(idempotency))
    }
    pub async fn Create(
        &self,
        params: &GenBetaAgentsEnvironmentsCreateRequest,
    ) -> Result<GenBetaAgentsEnvironmentInfo, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsEnvironmentsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsEnvironmentInfo, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/environments",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order", "type"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsEnvironmentsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsEnvironmentInfo, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        environmentId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsEnvironmentInfo>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/environments/{environment_id}",
                pathArgs: &[("environment_id", environmentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        environmentId: &str,
    ) -> Result<GenBetaAgentsEnvironmentInfo, Error> {
        self.PrepareRetrieve(environmentId)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsEnvironmentsFilesResource<'a> {
    pub fn PrepareCreate(
        &self,
        environmentId: &str,
        params: &GenBetaAgentsEnvironmentsFilesCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsEnvironmentsEnvironmentFile>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/environments/{environment_id}/files",
                pathArgs: &[("environment_id", environmentId)],
                fixedQuery: &[],
                bodyKeys: &["file_id", "path", "type", "data"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        environmentId: &str,
        params: &GenBetaAgentsEnvironmentsFilesCreateRequest,
    ) -> Result<GenBetaAgentsEnvironmentsEnvironmentFile, Error> {
        self.PrepareCreate(environmentId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        environmentId: &str,
        params: &GenBetaAgentsEnvironmentsFilesListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenBetaAgentsEnvironmentsEnvironmentFile, true>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/environments/{environment_id}/files",
                pathArgs: &[("environment_id", environmentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["limit", "order", "page", "path"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        environmentId: &str,
        params: &GenBetaAgentsEnvironmentsFilesListRequest,
    ) -> Result<IndexedNextPage<GenBetaAgentsEnvironmentsEnvironmentFile, true>, Error> {
        self.PrepareList(environmentId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsEnvironmentsTemplatesResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsEnvironmentsTemplatesCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsEnvironmentsEnvironmentTemplate>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/environments/templates",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "capability_directories",
                    "desktop",
                    "env",
                    "files",
                    "name",
                    "network",
                    "packages",
                    "plugins",
                    "setup_commands",
                    "skills",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        params: &GenBetaAgentsEnvironmentsTemplatesCreateRequest,
    ) -> Result<GenBetaAgentsEnvironmentsEnvironmentTemplate, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        environmentTemplateId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsEnvironmentsEnvironmentTemplateDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/agents/environments/templates/{environment_template_id}",
                pathArgs: &[("environment_template_id", environmentTemplateId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(
        &self,
        environmentTemplateId: &str,
    ) -> Result<GenBetaAgentsEnvironmentsEnvironmentTemplateDeleted, Error> {
        self.PrepareDelete(environmentTemplateId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsEnvironmentsTemplatesListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenBetaAgentsEnvironmentsEnvironmentTemplate, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/environments/templates",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsEnvironmentsTemplatesListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsEnvironmentsEnvironmentTemplate, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        environmentTemplateId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsEnvironmentsEnvironmentTemplate>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/environments/templates/{environment_template_id}",
                pathArgs: &[("environment_template_id", environmentTemplateId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        environmentTemplateId: &str,
    ) -> Result<GenBetaAgentsEnvironmentsEnvironmentTemplate, Error> {
        self.PrepareRetrieve(environmentTemplateId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        environmentTemplateId: &str,
        params: &GenBetaAgentsEnvironmentsTemplatesUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsEnvironmentsEnvironmentTemplate>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/environments/templates/{environment_template_id}",
                pathArgs: &[("environment_template_id", environmentTemplateId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "capability_directories",
                    "desktop",
                    "env",
                    "files",
                    "name",
                    "network",
                    "packages",
                    "plugins",
                    "setup_commands",
                    "skills",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        environmentTemplateId: &str,
        params: &GenBetaAgentsEnvironmentsTemplatesUpdateRequest,
    ) -> Result<GenBetaAgentsEnvironmentsEnvironmentTemplate, Error> {
        self.PrepareUpdate(environmentTemplateId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsHistoryStoresResource<'a> {
    pub fn Sessions(&self) -> GenBetaAgentsHistoryStoresSessionsResource<'a> {
        GenBetaAgentsHistoryStoresSessionsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsHistoryStoresCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsHistoryStore>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/history_stores",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["metadata", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        params: &GenBetaAgentsHistoryStoresCreateRequest,
    ) -> Result<GenBetaAgentsHistoryStore, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        storeId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsHistoryStoreDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/agents/history_stores/{store_id}",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(&self, storeId: &str) -> Result<GenBetaAgentsHistoryStoreDeleted, Error> {
        self.PrepareDelete(storeId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsHistoryStoresListRequest,
    ) -> Result<IndexedRequest<IndexedNextPage<GenBetaAgentsHistoryStore, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/history_stores",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["limit", "page"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsHistoryStoresListRequest,
    ) -> Result<IndexedNextPage<GenBetaAgentsHistoryStore, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        storeId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsHistoryStore>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/history_stores/{store_id}",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(&self, storeId: &str) -> Result<GenBetaAgentsHistoryStore, Error> {
        self.PrepareRetrieve(storeId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        storeId: &str,
        params: &GenBetaAgentsHistoryStoresUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsHistoryStore>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/history_stores/{store_id}",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &["metadata", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        storeId: &str,
        params: &GenBetaAgentsHistoryStoresUpdateRequest,
    ) -> Result<GenBetaAgentsHistoryStore, Error> {
        self.PrepareUpdate(storeId, params)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsHistoryStoresSessionsResource<'a> {
    pub fn PrepareList(
        &self,
        storeId: &str,
        params: &GenBetaAgentsHistoryStoresSessionsListRequest,
    ) -> Result<IndexedRequest<IndexedNextPage<GenBetaAgentSession, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/history_stores/{store_id}/sessions",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["limit", "page"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        storeId: &str,
        params: &GenBetaAgentsHistoryStoresSessionsListRequest,
    ) -> Result<IndexedNextPage<GenBetaAgentSession, true>, Error> {
        self.PrepareList(storeId, params)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsMemoryStoresResource<'a> {
    pub fn Notes(&self) -> GenBetaAgentsMemoryStoresNotesResource<'a> {
        GenBetaAgentsMemoryStoresNotesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsMemoryStoresCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsMemoryStore>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/memory_stores",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["metadata", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        params: &GenBetaAgentsMemoryStoresCreateRequest,
    ) -> Result<GenBetaAgentsMemoryStore, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsMemoryStoresListRequest,
    ) -> Result<IndexedRequest<IndexedNextPage<GenBetaAgentsMemoryStore, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/memory_stores",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["limit", "page"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsMemoryStoresListRequest,
    ) -> Result<IndexedNextPage<GenBetaAgentsMemoryStore, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        storeId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsMemoryStore>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/memory_stores/{store_id}",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(&self, storeId: &str) -> Result<GenBetaAgentsMemoryStore, Error> {
        self.PrepareRetrieve(storeId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        storeId: &str,
        params: &GenBetaAgentsMemoryStoresUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsMemoryStore>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/memory_stores/{store_id}",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &["metadata", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        storeId: &str,
        params: &GenBetaAgentsMemoryStoresUpdateRequest,
    ) -> Result<GenBetaAgentsMemoryStore, Error> {
        self.PrepareUpdate(storeId, params)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsMemoryStoresNotesResource<'a> {
    pub fn PrepareCreate(
        &self,
        storeId: &str,
        params: &GenBetaAgentsMemoryStoresNotesCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsMemoryStoresMemoryNote>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/memory_stores/{store_id}/notes",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &["content", "path"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        storeId: &str,
        params: &GenBetaAgentsMemoryStoresNotesCreateRequest,
    ) -> Result<GenBetaAgentsMemoryStoresMemoryNote, Error> {
        self.PrepareCreate(storeId, params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        storeId: &str,
        noteId: &str,
        params: &GenBetaAgentsMemoryStoresNotesDeleteRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsMemoryStoresMemoryNoteDeleted>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/agents/memory_stores/{store_id}/notes/{note_id}",
                pathArgs: &[("store_id", storeId), ("note_id", noteId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["expected_revision"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(
        &self,
        storeId: &str,
        noteId: &str,
        params: &GenBetaAgentsMemoryStoresNotesDeleteRequest,
    ) -> Result<GenBetaAgentsMemoryStoresMemoryNoteDeleted, Error> {
        self.PrepareDelete(storeId, noteId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        storeId: &str,
        params: &GenBetaAgentsMemoryStoresNotesListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenBetaAgentsMemoryStoresMemoryNoteMetadata, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/memory_stores/{store_id}/notes",
                pathArgs: &[("store_id", storeId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        storeId: &str,
        params: &GenBetaAgentsMemoryStoresNotesListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsMemoryStoresMemoryNoteMetadata, false>, Error> {
        self.PrepareList(storeId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        storeId: &str,
        noteId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsMemoryStoresMemoryNote>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/memory_stores/{store_id}/notes/{note_id}",
                pathArgs: &[("store_id", storeId), ("note_id", noteId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        storeId: &str,
        noteId: &str,
    ) -> Result<GenBetaAgentsMemoryStoresMemoryNote, Error> {
        self.PrepareRetrieve(storeId, noteId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        storeId: &str,
        noteId: &str,
        params: &GenBetaAgentsMemoryStoresNotesUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsMemoryStoresMemoryNote>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/memory_stores/{store_id}/notes/{note_id}",
                pathArgs: &[("store_id", storeId), ("note_id", noteId)],
                fixedQuery: &[],
                bodyKeys: &["content", "expected_revision"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        storeId: &str,
        noteId: &str,
        params: &GenBetaAgentsMemoryStoresNotesUpdateRequest,
    ) -> Result<GenBetaAgentsMemoryStoresMemoryNote, Error> {
        self.PrepareUpdate(storeId, noteId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsResource<'a> {
    pub fn Artifacts(&self) -> GenBetaAgentsSessionsArtifactsResource<'a> {
        GenBetaAgentsSessionsArtifactsResource {
            client: self.client,
        }
    }
    pub fn Events(&self) -> GenBetaAgentsSessionsEventsResource<'a> {
        GenBetaAgentsSessionsEventsResource {
            client: self.client,
        }
    }
    pub fn Items(&self) -> GenBetaAgentsSessionsItemsResource<'a> {
        GenBetaAgentsSessionsItemsResource {
            client: self.client,
        }
    }
    pub fn OutcomeEvaluations(&self) -> GenBetaAgentsSessionsOutcomeEvaluationsResource<'a> {
        GenBetaAgentsSessionsOutcomeEvaluationsResource {
            client: self.client,
        }
    }
    pub fn Subagents(&self) -> GenBetaAgentsSessionsSubagentsResource<'a> {
        GenBetaAgentsSessionsSubagentsResource {
            client: self.client,
        }
    }
    pub fn Traces(&self) -> GenBetaAgentsSessionsTracesResource<'a> {
        GenBetaAgentsSessionsTracesResource {
            client: self.client,
        }
    }
    pub fn Turns(&self) -> GenBetaAgentsSessionsTurnsResource<'a> {
        GenBetaAgentsSessionsTurnsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsSessionsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentSession>, Error> {
        let values = serde_json::to_value(params)?;
        if values.get("stream").and_then(Value::as_bool) == Some(true) {
            return Err(Error::InvalidRequest("Use the streaming operation".into()));
        }
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/sessions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "stream",
                    "access_programs",
                    "agent",
                    "agent_id",
                    "environment",
                    "events",
                    "expires_after",
                    "input",
                    "metadata",
                    "prompt_cache_options",
                    "review",
                    "spend_control",
                    "stream_options",
                    "vault_ids",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        params: &GenBetaAgentsSessionsCreateRequest,
    ) -> Result<GenBetaAgentSession, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub async fn CreateStream(
        &self,
        params: &GenBetaAgentsSessionsCreateRequest,
    ) -> Result<SseStream, Error> {
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenBetaAgentSession>(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/sessions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "stream",
                    "access_programs",
                    "agent",
                    "agent_id",
                    "environment",
                    "events",
                    "expires_after",
                    "input",
                    "metadata",
                    "prompt_cache_options",
                    "review",
                    "spend_control",
                    "stream_options",
                    "vault_ids",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))?
        .OpenEvents(self.client)
        .await
    }
    pub fn PrepareDelete(
        &self,
        sessionId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentSessionDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/agents/sessions/{session_id}",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(&self, sessionId: &str) -> Result<GenBetaAgentSessionDeleted, Error> {
        self.PrepareDelete(sessionId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsSessionsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentSession, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "after", "agent_id", "fleet_id", "limit", "metadata", "order",
                ],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsSessionsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentSession, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        sessionId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentSession>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(&self, sessionId: &str) -> Result<GenBetaAgentSession, Error> {
        self.PrepareRetrieve(sessionId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentSession>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/sessions/{session_id}",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "access_programs",
                    "agent",
                    "expires_after",
                    "metadata",
                    "prompt_cache_options",
                    "review",
                    "spend_control",
                    "vault_ids",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsUpdateRequest,
    ) -> Result<GenBetaAgentSession, Error> {
        self.PrepareUpdate(sessionId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsArtifactsResource<'a> {
    pub fn PrepareDelete(
        &self,
        sessionId: &str,
        artifactId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsSessionsSessionArtifactDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/agents/sessions/{session_id}/artifacts/{artifact_id}",
                pathArgs: &[("session_id", sessionId), ("artifact_id", artifactId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(
        &self,
        sessionId: &str,
        artifactId: &str,
    ) -> Result<GenBetaAgentsSessionsSessionArtifactDeleted, Error> {
        self.PrepareDelete(sessionId, artifactId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsArtifactsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsSessionsSessionArtifact, false>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/artifacts",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "environment_id", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsArtifactsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsSessionsSessionArtifact, false>, Error> {
        self.PrepareList(sessionId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        sessionId: &str,
        artifactId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsSessionsSessionArtifact>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/artifacts/{artifact_id}",
                pathArgs: &[("session_id", sessionId), ("artifact_id", artifactId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        sessionId: &str,
        artifactId: &str,
    ) -> Result<GenBetaAgentsSessionsSessionArtifact, Error> {
        self.PrepareRetrieve(sessionId, artifactId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsEventsResource<'a> {
    pub fn PrepareCreate(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsEventsCreateRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let mut values = serde_json::to_value(params)?;
        let idempotency = values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected parameters".into()))?
            .remove("idempotency_key")
            .map(serde_json::from_value::<Option<String>>)
            .transpose()?
            .flatten();
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/agents/sessions/{session_id}/events",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &["events"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
        .map(|plan| plan.FixedAccept("*/*"))
        .and_then(|plan| plan.PinnedIdempotency(idempotency))
    }
    pub async fn Create(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsEventsCreateRequest,
    ) -> Result<(), Error> {
        self.PrepareCreate(sessionId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsItemsResource<'a> {
    pub fn PrepareList(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<Value, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/items",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsItemsListRequest,
    ) -> Result<IndexedPage<Value, false>, Error> {
        self.PrepareList(sessionId, params)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsSessionsOutcomeEvaluationsResource<'a> {
    pub fn PrepareList(
        &self,
        sessionId: &str,
        outcomeId: &str,
        params: &GenBetaAgentsSessionsOutcomeEvaluationsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsSessionsOutcomeEvaluation, false>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/outcomes/{outcome_id}/evaluations",
                pathArgs: &[("session_id", sessionId), ("outcome_id", outcomeId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        outcomeId: &str,
        params: &GenBetaAgentsSessionsOutcomeEvaluationsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsSessionsOutcomeEvaluation, false>, Error> {
        self.PrepareList(sessionId, outcomeId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        sessionId: &str,
        outcomeId: &str,
        evaluationId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsSessionsOutcomeEvaluation>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(IndexedRoute {method:Method::GET,path:"/agents/sessions/{session_id}/outcomes/{outcome_id}/evaluations/{evaluation_id}",pathArgs:&[("session_id",sessionId), ("outcome_id",outcomeId), ("evaluation_id",evaluationId)],fixedQuery:&[],bodyKeys:&[],queryKeys:&[],betaKey:None},values).map(|plan|plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        sessionId: &str,
        outcomeId: &str,
        evaluationId: &str,
    ) -> Result<GenBetaAgentsSessionsOutcomeEvaluation, Error> {
        self.PrepareRetrieve(sessionId, outcomeId, evaluationId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsSubagentsResource<'a> {
    pub fn Items(&self) -> GenBetaAgentsSessionsSubagentsItemsResource<'a> {
        GenBetaAgentsSessionsSubagentsItemsResource {
            client: self.client,
        }
    }
    pub fn Turns(&self) -> GenBetaAgentsSessionsSubagentsTurnsResource<'a> {
        GenBetaAgentsSessionsSubagentsTurnsResource {
            client: self.client,
        }
    }
    pub fn PrepareList(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsSubagentsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaSubagent, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/subagents",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsSubagentsListRequest,
    ) -> Result<IndexedPage<GenBetaSubagent, false>, Error> {
        self.PrepareList(sessionId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        sessionId: &str,
        subagentId: &str,
    ) -> Result<IndexedRequest<GenBetaSubagent>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/subagents/{subagent_id}",
                pathArgs: &[("session_id", sessionId), ("subagent_id", subagentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        sessionId: &str,
        subagentId: &str,
    ) -> Result<GenBetaSubagent, Error> {
        self.PrepareRetrieve(sessionId, subagentId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsSubagentsItemsResource<'a> {
    pub fn PrepareList(
        &self,
        sessionId: &str,
        subagentId: &str,
        params: &GenBetaAgentsSessionsSubagentsItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<Value, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/subagents/{subagent_id}/items",
                pathArgs: &[("session_id", sessionId), ("subagent_id", subagentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        subagentId: &str,
        params: &GenBetaAgentsSessionsSubagentsItemsListRequest,
    ) -> Result<IndexedPage<Value, false>, Error> {
        self.PrepareList(sessionId, subagentId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsSubagentsTurnsResource<'a> {
    pub fn Items(&self) -> GenBetaAgentsSessionsSubagentsTurnsItemsResource<'a> {
        GenBetaAgentsSessionsSubagentsTurnsItemsResource {
            client: self.client,
        }
    }
    pub fn PrepareList(
        &self,
        sessionId: &str,
        subagentId: &str,
        params: &GenBetaAgentsSessionsSubagentsTurnsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsSessionsTurn, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/subagents/{subagent_id}/turns",
                pathArgs: &[("session_id", sessionId), ("subagent_id", subagentId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        subagentId: &str,
        params: &GenBetaAgentsSessionsSubagentsTurnsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsSessionsTurn, false>, Error> {
        self.PrepareList(sessionId, subagentId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        sessionId: &str,
        subagentId: &str,
        turnId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsSessionsTurn>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/subagents/{subagent_id}/turns/{turn_id}",
                pathArgs: &[
                    ("session_id", sessionId),
                    ("subagent_id", subagentId),
                    ("turn_id", turnId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        sessionId: &str,
        subagentId: &str,
        turnId: &str,
    ) -> Result<GenBetaAgentsSessionsTurn, Error> {
        self.PrepareRetrieve(sessionId, subagentId, turnId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsSubagentsTurnsItemsResource<'a> {
    pub fn PrepareList(
        &self,
        sessionId: &str,
        subagentId: &str,
        turnId: &str,
        params: &GenBetaAgentsSessionsSubagentsTurnsItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<Value, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/subagents/{subagent_id}/turns/{turn_id}/items",
                pathArgs: &[
                    ("session_id", sessionId),
                    ("subagent_id", subagentId),
                    ("turn_id", turnId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        subagentId: &str,
        turnId: &str,
        params: &GenBetaAgentsSessionsSubagentsTurnsItemsListRequest,
    ) -> Result<IndexedPage<Value, false>, Error> {
        self.PrepareList(sessionId, subagentId, turnId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsTracesResource<'a> {
    pub fn PrepareList(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsTracesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsSessionsSessionTrace, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/traces",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsTracesListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsSessionsSessionTrace, false>, Error> {
        self.PrepareList(sessionId, params)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsSessionsTurnsResource<'a> {
    pub fn Items(&self) -> GenBetaAgentsSessionsTurnsItemsResource<'a> {
        GenBetaAgentsSessionsTurnsItemsResource {
            client: self.client,
        }
    }
    pub fn PrepareList(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsTurnsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsSessionsTurn, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/turns",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        params: &GenBetaAgentsSessionsTurnsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsSessionsTurn, false>, Error> {
        self.PrepareList(sessionId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        sessionId: &str,
        turnId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsSessionsTurn>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/turns/{turn_id}",
                pathArgs: &[("session_id", sessionId), ("turn_id", turnId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        sessionId: &str,
        turnId: &str,
    ) -> Result<GenBetaAgentsSessionsTurn, Error> {
        self.PrepareRetrieve(sessionId, turnId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsSessionsTurnsItemsResource<'a> {
    pub fn PrepareList(
        &self,
        sessionId: &str,
        turnId: &str,
        params: &GenBetaAgentsSessionsTurnsItemsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<Value, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/agents/sessions/{session_id}/turns/{turn_id}/items",
                pathArgs: &[("session_id", sessionId), ("turn_id", turnId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        sessionId: &str,
        turnId: &str,
        params: &GenBetaAgentsSessionsTurnsItemsListRequest,
    ) -> Result<IndexedPage<Value, true>, Error> {
        self.PrepareList(sessionId, turnId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAgentsVaultsResource<'a> {
    pub fn Credentials(&self) -> GenBetaAgentsVaultsCredentialsResource<'a> {
        GenBetaAgentsVaultsCredentialsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAgentsVaultsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsVault>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vaults",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["metadata", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        params: &GenBetaAgentsVaultsCreateRequest,
    ) -> Result<GenBetaAgentsVault, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        vaultId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsVaultDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/vaults/{vault_id}",
                pathArgs: &[("vault_id", vaultId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(&self, vaultId: &str) -> Result<GenBetaAgentsVaultDeleted, Error> {
        self.PrepareDelete(vaultId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAgentsVaultsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsVault, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vaults",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "metadata", "order", "status"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaAgentsVaultsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsVault, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        vaultId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsVault>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vaults/{vault_id}",
                pathArgs: &[("vault_id", vaultId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(&self, vaultId: &str) -> Result<GenBetaAgentsVault, Error> {
        self.PrepareRetrieve(vaultId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        vaultId: &str,
        params: &GenBetaAgentsVaultsUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsVault>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vaults/{vault_id}",
                pathArgs: &[("vault_id", vaultId)],
                fixedQuery: &[],
                bodyKeys: &["metadata", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        vaultId: &str,
        params: &GenBetaAgentsVaultsUpdateRequest,
    ) -> Result<GenBetaAgentsVault, Error> {
        self.PrepareUpdate(vaultId, params)?.Send(self.client).await
    }
}

impl<'a> GenBetaAgentsVaultsCredentialsResource<'a> {
    pub fn PrepareCreate(
        &self,
        vaultId: &str,
        params: &GenBetaAgentsVaultsCredentialsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsVaultsCredential>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vaults/{vault_id}/credentials",
                pathArgs: &[("vault_id", vaultId)],
                fixedQuery: &[],
                bodyKeys: &["auth", "name", "metadata"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Create(
        &self,
        vaultId: &str,
        params: &GenBetaAgentsVaultsCredentialsCreateRequest,
    ) -> Result<GenBetaAgentsVaultsCredential, Error> {
        self.PrepareCreate(vaultId, params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        vaultId: &str,
        credentialId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsVaultsCredentialDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/vaults/{vault_id}/credentials/{credential_id}",
                pathArgs: &[("vault_id", vaultId), ("credential_id", credentialId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Delete(
        &self,
        vaultId: &str,
        credentialId: &str,
    ) -> Result<GenBetaAgentsVaultsCredentialDeleted, Error> {
        self.PrepareDelete(vaultId, credentialId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        vaultId: &str,
        params: &GenBetaAgentsVaultsCredentialsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAgentsVaultsCredential, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vaults/{vault_id}/credentials",
                pathArgs: &[("vault_id", vaultId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "metadata", "order", "status"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn List(
        &self,
        vaultId: &str,
        params: &GenBetaAgentsVaultsCredentialsListRequest,
    ) -> Result<IndexedPage<GenBetaAgentsVaultsCredential, false>, Error> {
        self.PrepareList(vaultId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        vaultId: &str,
        credentialId: &str,
    ) -> Result<IndexedRequest<GenBetaAgentsVaultsCredential>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/vaults/{vault_id}/credentials/{credential_id}",
                pathArgs: &[("vault_id", vaultId), ("credential_id", credentialId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Retrieve(
        &self,
        vaultId: &str,
        credentialId: &str,
    ) -> Result<GenBetaAgentsVaultsCredential, Error> {
        self.PrepareRetrieve(vaultId, credentialId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        vaultId: &str,
        credentialId: &str,
        params: &GenBetaAgentsVaultsCredentialsUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAgentsVaultsCredential>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/vaults/{vault_id}/credentials/{credential_id}",
                pathArgs: &[("vault_id", vaultId), ("credential_id", credentialId)],
                fixedQuery: &[],
                bodyKeys: &["auth", "metadata"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("agents=v1"))
    }
    pub async fn Update(
        &self,
        vaultId: &str,
        credentialId: &str,
        params: &GenBetaAgentsVaultsCredentialsUpdateRequest,
    ) -> Result<GenBetaAgentsVaultsCredential, Error> {
        self.PrepareUpdate(vaultId, credentialId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaAssistantsResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenBetaAssistantsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaAssistant>, Error> {
        self.client
            .PrepareDeprecated("client.beta.assistants.create", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/assistants",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &[
                            "model",
                            "description",
                            "instructions",
                            "metadata",
                            "name",
                            "reasoning_effort",
                            "response_format",
                            "temperature",
                            "tool_resources",
                            "tools",
                            "top_p",
                        ],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Create(
        &self,
        params: &GenBetaAssistantsCreateRequest,
    ) -> Result<GenBetaAssistant, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        assistantId: &str,
    ) -> Result<IndexedRequest<GenBetaAssistantDeleted>, Error> {
        self.client
            .PrepareDeprecated("client.beta.assistants.delete", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::DELETE,
                        path: "/assistants/{assistant_id}",
                        pathArgs: &[("assistant_id", assistantId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Delete(&self, assistantId: &str) -> Result<GenBetaAssistantDeleted, Error> {
        self.PrepareDelete(assistantId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaAssistantsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaAssistant, false>>, Error> {
        self.client
            .PrepareDeprecated("client.beta.assistants.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/assistants",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "before", "limit", "order"],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn List(
        &self,
        params: &GenBetaAssistantsListRequest,
    ) -> Result<IndexedPage<GenBetaAssistant, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        assistantId: &str,
    ) -> Result<IndexedRequest<GenBetaAssistant>, Error> {
        self.client
            .PrepareDeprecated("client.beta.assistants.retrieve", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/assistants/{assistant_id}",
                        pathArgs: &[("assistant_id", assistantId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Retrieve(&self, assistantId: &str) -> Result<GenBetaAssistant, Error> {
        self.PrepareRetrieve(assistantId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        assistantId: &str,
        params: &GenBetaAssistantsUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaAssistant>, Error> {
        self.client
            .PrepareDeprecated("client.beta.assistants.update", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/assistants/{assistant_id}",
                        pathArgs: &[("assistant_id", assistantId)],
                        fixedQuery: &[],
                        bodyKeys: &[
                            "model",
                            "description",
                            "instructions",
                            "metadata",
                            "name",
                            "reasoning_effort",
                            "response_format",
                            "temperature",
                            "tool_resources",
                            "tools",
                            "top_p",
                        ],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Update(
        &self,
        assistantId: &str,
        params: &GenBetaAssistantsUpdateRequest,
    ) -> Result<GenBetaAssistant, Error> {
        self.PrepareUpdate(assistantId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaChatkitResource<'a> {
    pub fn Sessions(&self) -> GenBetaChatkitSessionsResource<'a> {
        GenBetaChatkitSessionsResource {
            client: self.client,
        }
    }
    pub fn Threads(&self) -> GenBetaChatkitThreadsResource<'a> {
        GenBetaChatkitThreadsResource {
            client: self.client,
        }
    }
}

impl<'a> GenBetaChatkitSessionsResource<'a> {
    pub fn PrepareCancel(
        &self,
        sessionId: &str,
    ) -> Result<IndexedRequest<GenBetaChatkitChatSession>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/chatkit/sessions/{session_id}/cancel",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("chatkit_beta=v1"))
    }
    pub async fn Cancel(&self, sessionId: &str) -> Result<GenBetaChatkitChatSession, Error> {
        self.PrepareCancel(sessionId)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaChatkitSessionsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaChatkitChatSession>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/chatkit/sessions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "user",
                    "workflow",
                    "chatkit_configuration",
                    "expires_after",
                    "rate_limits",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("chatkit_beta=v1"))
    }
    pub async fn Create(
        &self,
        params: &GenBetaChatkitSessionsCreateRequest,
    ) -> Result<GenBetaChatkitChatSession, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
}

impl<'a> GenBetaChatkitThreadsResource<'a> {
    pub fn PrepareDelete(
        &self,
        threadId: &str,
    ) -> Result<IndexedRequest<GenBetaChatkitThreadDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/chatkit/threads/{thread_id}",
                pathArgs: &[("thread_id", threadId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("chatkit_beta=v1"))
    }
    pub async fn Delete(
        &self,
        threadId: &str,
    ) -> Result<GenBetaChatkitThreadDeleteResponse, Error> {
        self.PrepareDelete(threadId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenBetaChatkitThreadsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaChatkitChatKitThread, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/chatkit/threads",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "limit", "order", "user"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("chatkit_beta=v1"))
    }
    pub async fn List(
        &self,
        params: &GenBetaChatkitThreadsListRequest,
    ) -> Result<IndexedPage<GenBetaChatkitChatKitThread, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareListItems(
        &self,
        threadId: &str,
        params: &GenBetaChatkitThreadsListItemsRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenDataRootUnion, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/chatkit/threads/{thread_id}/items",
                pathArgs: &[("thread_id", threadId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("chatkit_beta=v1"))
    }
    pub async fn ListItems(
        &self,
        threadId: &str,
        params: &GenBetaChatkitThreadsListItemsRequest,
    ) -> Result<IndexedPage<GenDataRootUnion, true>, Error> {
        self.PrepareListItems(threadId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        threadId: &str,
    ) -> Result<IndexedRequest<GenBetaChatkitChatKitThread>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/chatkit/threads/{thread_id}",
                pathArgs: &[("thread_id", threadId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("chatkit_beta=v1"))
    }
    pub async fn Retrieve(&self, threadId: &str) -> Result<GenBetaChatkitChatKitThread, Error> {
        self.PrepareRetrieve(threadId)?.Send(self.client).await
    }
}

impl<'a> GenBetaThreadsResource<'a> {
    pub fn Messages(&self) -> GenBetaThreadsMessagesResource<'a> {
        GenBetaThreadsMessagesResource {
            client: self.client,
        }
    }
    pub fn Runs(&self) -> GenBetaThreadsRunsResource<'a> {
        GenBetaThreadsRunsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenBetaThreadsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaThread>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.create", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &["messages", "metadata", "tool_resources"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Create(
        &self,
        params: &GenBetaThreadsCreateRequest,
    ) -> Result<GenBetaThread, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareCreateAndRun(
        &self,
        params: &GenBetaThreadsCreateAndRunRequest,
    ) -> Result<IndexedRequest<GenBetaThreadsRun>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.create_and_run", || {
                let values = serde_json::to_value(params)?;
                if values.get("stream").and_then(Value::as_bool) == Some(true) {
                    return Err(Error::InvalidRequest("Use the streaming operation".into()));
                }
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/runs",
                        pathArgs: &[],
                        fixedQuery: &[],
                        bodyKeys: &[
                            "model",
                            "stream",
                            "assistant_id",
                            "instructions",
                            "max_completion_tokens",
                            "max_prompt_tokens",
                            "metadata",
                            "parallel_tool_calls",
                            "response_format",
                            "temperature",
                            "thread",
                            "tool_choice",
                            "tool_resources",
                            "tools",
                            "top_p",
                            "truncation_strategy",
                        ],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn CreateAndRun(
        &self,
        params: &GenBetaThreadsCreateAndRunRequest,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.PrepareCreateAndRun(params)?.Send(self.client).await
    }
    pub async fn CreateAndRunStream(
        &self,
        params: &GenBetaThreadsCreateAndRunRequest,
    ) -> Result<SseStream, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.create_and_run");
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenBetaThreadsRun>(
            IndexedRoute {
                method: Method::POST,
                path: "/threads/runs",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "assistant_id",
                    "instructions",
                    "max_completion_tokens",
                    "max_prompt_tokens",
                    "metadata",
                    "parallel_tool_calls",
                    "response_format",
                    "temperature",
                    "thread",
                    "tool_choice",
                    "tool_resources",
                    "tools",
                    "top_p",
                    "truncation_strategy",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))?
        .OpenEvents(self.client)
        .await
    }
    pub fn PrepareDelete(
        &self,
        threadId: &str,
    ) -> Result<IndexedRequest<GenBetaThreadDeleted>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.delete", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::DELETE,
                        path: "/threads/{thread_id}",
                        pathArgs: &[("thread_id", threadId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Delete(&self, threadId: &str) -> Result<GenBetaThreadDeleted, Error> {
        self.PrepareDelete(threadId)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(&self, threadId: &str) -> Result<IndexedRequest<GenBetaThread>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.retrieve", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/threads/{thread_id}",
                        pathArgs: &[("thread_id", threadId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Retrieve(&self, threadId: &str) -> Result<GenBetaThread, Error> {
        self.PrepareRetrieve(threadId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        threadId: &str,
        params: &GenBetaThreadsUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaThread>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.update", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/{thread_id}",
                        pathArgs: &[("thread_id", threadId)],
                        fixedQuery: &[],
                        bodyKeys: &["metadata", "tool_resources"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Update(
        &self,
        threadId: &str,
        params: &GenBetaThreadsUpdateRequest,
    ) -> Result<GenBetaThread, Error> {
        self.PrepareUpdate(threadId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaThreadsMessagesResource<'a> {
    pub fn PrepareCreate(
        &self,
        threadId: &str,
        params: &GenBetaThreadsMessagesCreateRequest,
    ) -> Result<IndexedRequest<GenBetaThreadsMessage>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.messages.create", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/{thread_id}/messages",
                        pathArgs: &[("thread_id", threadId)],
                        fixedQuery: &[],
                        bodyKeys: &["content", "role", "attachments", "metadata"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Create(
        &self,
        threadId: &str,
        params: &GenBetaThreadsMessagesCreateRequest,
    ) -> Result<GenBetaThreadsMessage, Error> {
        self.PrepareCreate(threadId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        threadId: &str,
        messageId: &str,
    ) -> Result<IndexedRequest<GenBetaThreadsMessageDeleted>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.messages.delete", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::DELETE,
                        path: "/threads/{thread_id}/messages/{message_id}",
                        pathArgs: &[("thread_id", threadId), ("message_id", messageId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Delete(
        &self,
        threadId: &str,
        messageId: &str,
    ) -> Result<GenBetaThreadsMessageDeleted, Error> {
        self.PrepareDelete(threadId, messageId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        threadId: &str,
        params: &GenBetaThreadsMessagesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaThreadsMessage, false>>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.messages.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/threads/{thread_id}/messages",
                        pathArgs: &[("thread_id", threadId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "before", "limit", "order", "run_id"],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn List(
        &self,
        threadId: &str,
        params: &GenBetaThreadsMessagesListRequest,
    ) -> Result<IndexedPage<GenBetaThreadsMessage, false>, Error> {
        self.PrepareList(threadId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        threadId: &str,
        messageId: &str,
    ) -> Result<IndexedRequest<GenBetaThreadsMessage>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.messages.retrieve", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/threads/{thread_id}/messages/{message_id}",
                        pathArgs: &[("thread_id", threadId), ("message_id", messageId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Retrieve(
        &self,
        threadId: &str,
        messageId: &str,
    ) -> Result<GenBetaThreadsMessage, Error> {
        self.PrepareRetrieve(threadId, messageId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        threadId: &str,
        messageId: &str,
        params: &GenBetaThreadsMessagesUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaThreadsMessage>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.messages.update", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/{thread_id}/messages/{message_id}",
                        pathArgs: &[("thread_id", threadId), ("message_id", messageId)],
                        fixedQuery: &[],
                        bodyKeys: &["metadata"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Update(
        &self,
        threadId: &str,
        messageId: &str,
        params: &GenBetaThreadsMessagesUpdateRequest,
    ) -> Result<GenBetaThreadsMessage, Error> {
        self.PrepareUpdate(threadId, messageId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaThreadsRunsResource<'a> {
    pub fn Steps(&self) -> GenBetaThreadsRunsStepsResource<'a> {
        GenBetaThreadsRunsStepsResource {
            client: self.client,
        }
    }
    pub fn PrepareCancel(
        &self,
        threadId: &str,
        runId: &str,
    ) -> Result<IndexedRequest<GenBetaThreadsRun>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.cancel", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/{thread_id}/runs/{run_id}/cancel",
                        pathArgs: &[("thread_id", threadId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Cancel(&self, threadId: &str, runId: &str) -> Result<GenBetaThreadsRun, Error> {
        self.PrepareCancel(threadId, runId)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        threadId: &str,
        params: &GenBetaThreadsRunsCreateRequest,
    ) -> Result<IndexedRequest<GenBetaThreadsRun>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.create", || {
                let values = serde_json::to_value(params)?;
                if values.get("stream").and_then(Value::as_bool) == Some(true) {
                    return Err(Error::InvalidRequest("Use the streaming operation".into()));
                }
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/{thread_id}/runs",
                        pathArgs: &[("thread_id", threadId)],
                        fixedQuery: &[],
                        bodyKeys: &[
                            "model",
                            "stream",
                            "assistant_id",
                            "additional_instructions",
                            "additional_messages",
                            "instructions",
                            "max_completion_tokens",
                            "max_prompt_tokens",
                            "metadata",
                            "parallel_tool_calls",
                            "reasoning_effort",
                            "response_format",
                            "temperature",
                            "tool_choice",
                            "tools",
                            "top_p",
                            "truncation_strategy",
                        ],
                        queryKeys: &["include"],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Create(
        &self,
        threadId: &str,
        params: &GenBetaThreadsRunsCreateRequest,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.PrepareCreate(threadId, params)?
            .Send(self.client)
            .await
    }
    pub async fn CreateStream(
        &self,
        threadId: &str,
        params: &GenBetaThreadsRunsCreateRequest,
    ) -> Result<SseStream, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.create");
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenBetaThreadsRun>(
            IndexedRoute {
                method: Method::POST,
                path: "/threads/{thread_id}/runs",
                pathArgs: &[("thread_id", threadId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "stream",
                    "assistant_id",
                    "additional_instructions",
                    "additional_messages",
                    "instructions",
                    "max_completion_tokens",
                    "max_prompt_tokens",
                    "metadata",
                    "parallel_tool_calls",
                    "reasoning_effort",
                    "response_format",
                    "temperature",
                    "tool_choice",
                    "tools",
                    "top_p",
                    "truncation_strategy",
                ],
                queryKeys: &["include"],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))?
        .OpenEvents(self.client)
        .await
    }
    pub fn PrepareList(
        &self,
        threadId: &str,
        params: &GenBetaThreadsRunsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaThreadsRun, false>>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/threads/{thread_id}/runs",
                        pathArgs: &[("thread_id", threadId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "before", "limit", "order"],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn List(
        &self,
        threadId: &str,
        params: &GenBetaThreadsRunsListRequest,
    ) -> Result<IndexedPage<GenBetaThreadsRun, false>, Error> {
        self.PrepareList(threadId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        threadId: &str,
        runId: &str,
    ) -> Result<IndexedRequest<GenBetaThreadsRun>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.retrieve", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/threads/{thread_id}/runs/{run_id}",
                        pathArgs: &[("thread_id", threadId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Retrieve(&self, threadId: &str, runId: &str) -> Result<GenBetaThreadsRun, Error> {
        self.PrepareRetrieve(threadId, runId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareSubmitToolOutputs(
        &self,
        threadId: &str,
        runId: &str,
        params: &GenBetaThreadsRunsSubmitToolOutputsRequest,
    ) -> Result<IndexedRequest<GenBetaThreadsRun>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.submit_tool_outputs", || {
                let values = serde_json::to_value(params)?;
                if values.get("stream").and_then(Value::as_bool) == Some(true) {
                    return Err(Error::InvalidRequest("Use the streaming operation".into()));
                }
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/{thread_id}/runs/{run_id}/submit_tool_outputs",
                        pathArgs: &[("thread_id", threadId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &["stream", "tool_outputs"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn SubmitToolOutputs(
        &self,
        threadId: &str,
        runId: &str,
        params: &GenBetaThreadsRunsSubmitToolOutputsRequest,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.PrepareSubmitToolOutputs(threadId, runId, params)?
            .Send(self.client)
            .await
    }
    pub async fn SubmitToolOutputsStream(
        &self,
        threadId: &str,
        runId: &str,
        params: &GenBetaThreadsRunsSubmitToolOutputsRequest,
    ) -> Result<SseStream, Error> {
        self.client
            .ReportDeprecation("client.beta.threads.runs.submit_tool_outputs");
        let mut values = serde_json::to_value(params)?;
        values
            .as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected params object".into()))?
            .insert("stream".into(), Value::Bool(true));
        PrepareIndexed::<GenBetaThreadsRun>(
            IndexedRoute {
                method: Method::POST,
                path: "/threads/{thread_id}/runs/{run_id}/submit_tool_outputs",
                pathArgs: &[("thread_id", threadId), ("run_id", runId)],
                fixedQuery: &[],
                bodyKeys: &["stream", "tool_outputs"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedBeta("assistants=v2"))?
        .OpenEvents(self.client)
        .await
    }
    pub fn PrepareUpdate(
        &self,
        threadId: &str,
        runId: &str,
        params: &GenBetaThreadsRunsUpdateRequest,
    ) -> Result<IndexedRequest<GenBetaThreadsRun>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.update", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::POST,
                        path: "/threads/{thread_id}/runs/{run_id}",
                        pathArgs: &[("thread_id", threadId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &["metadata"],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Update(
        &self,
        threadId: &str,
        runId: &str,
        params: &GenBetaThreadsRunsUpdateRequest,
    ) -> Result<GenBetaThreadsRun, Error> {
        self.PrepareUpdate(threadId, runId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenBetaThreadsRunsStepsResource<'a> {
    pub fn PrepareList(
        &self,
        threadId: &str,
        runId: &str,
        params: &GenBetaThreadsRunsStepsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenBetaThreadsRunsRunStep, false>>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.steps.list", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/threads/{thread_id}/runs/{run_id}/steps",
                        pathArgs: &[("thread_id", threadId), ("run_id", runId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["after", "before", "include", "limit", "order"],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn List(
        &self,
        threadId: &str,
        runId: &str,
        params: &GenBetaThreadsRunsStepsListRequest,
    ) -> Result<IndexedPage<GenBetaThreadsRunsRunStep, false>, Error> {
        self.PrepareList(threadId, runId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        threadId: &str,
        runId: &str,
        stepId: &str,
        params: &GenBetaThreadsRunsStepsRetrieveRequest,
    ) -> Result<IndexedRequest<GenBetaThreadsRunsRunStep>, Error> {
        self.client
            .PrepareDeprecated("client.beta.threads.runs.steps.retrieve", || {
                let values = serde_json::to_value(params)?;
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/threads/{thread_id}/runs/{run_id}/steps/{step_id}",
                        pathArgs: &[
                            ("thread_id", threadId),
                            ("run_id", runId),
                            ("step_id", stepId),
                        ],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &["include"],
                        betaKey: None,
                    },
                    values,
                )
                .map(|plan| plan.FixedBeta("assistants=v2"))
            })
    }
    pub async fn Retrieve(
        &self,
        threadId: &str,
        runId: &str,
        stepId: &str,
        params: &GenBetaThreadsRunsStepsRetrieveRequest,
    ) -> Result<GenBetaThreadsRunsRunStep, Error> {
        self.PrepareRetrieve(threadId, runId, stepId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenContainersResource<'a> {
    pub fn Files(&self) -> GenContainersFilesResource<'a> {
        GenContainersFilesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenContainersCreateRequest,
    ) -> Result<IndexedRequest<GenContainerCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/containers",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "name",
                    "expires_after",
                    "file_ids",
                    "memory_limit",
                    "network_policy",
                    "skills",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenContainersCreateRequest,
    ) -> Result<GenContainerCreateResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(&self, containerId: &str) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/containers/{container_id}",
                pathArgs: &[("container_id", containerId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Delete(&self, containerId: &str) -> Result<(), Error> {
        self.PrepareDelete(containerId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenContainersListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenContainerListResponse, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/containers",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "name", "order"],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(
        &self,
        params: &GenContainersListRequest,
    ) -> Result<IndexedPage<GenContainerListResponse, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        containerId: &str,
    ) -> Result<IndexedRequest<GenContainerRetrieveResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/containers/{container_id}",
                pathArgs: &[("container_id", containerId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, containerId: &str) -> Result<GenContainerRetrieveResponse, Error> {
        self.PrepareRetrieve(containerId)?.Send(self.client).await
    }
}

impl<'a> GenContainersFilesResource<'a> {
    pub fn PrepareDelete(
        &self,
        containerId: &str,
        fileId: &str,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/containers/{container_id}/files/{file_id}",
                pathArgs: &[("container_id", containerId), ("file_id", fileId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Delete(&self, containerId: &str, fileId: &str) -> Result<(), Error> {
        self.PrepareDelete(containerId, fileId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        containerId: &str,
        params: &GenContainersFilesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenContainersFileListResponse, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/containers/{container_id}/files",
                pathArgs: &[("container_id", containerId)],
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
        containerId: &str,
        params: &GenContainersFilesListRequest,
    ) -> Result<IndexedPage<GenContainersFileListResponse, false>, Error> {
        self.PrepareList(containerId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        containerId: &str,
        fileId: &str,
    ) -> Result<IndexedRequest<GenContainersFileRetrieveResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/containers/{container_id}/files/{file_id}",
                pathArgs: &[("container_id", containerId), ("file_id", fileId)],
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
        containerId: &str,
        fileId: &str,
    ) -> Result<GenContainersFileRetrieveResponse, Error> {
        self.PrepareRetrieve(containerId, fileId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenLiveResource<'a> {
    pub fn Sessions(&self) -> GenLiveSessionsResource<'a> {
        GenLiveSessionsResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenLiveCreateRequest,
    ) -> Result<IndexedRequest<GenLiveLiveCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/live/sessions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["session", "transport"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenLiveCreateRequest,
    ) -> Result<GenLiveLiveCreateResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
}

impl<'a> GenLiveSessionsResource<'a> {
    pub fn PrepareAccept(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsAcceptRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/live/sessions/{session_id}/accept",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &["session"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Accept(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsAcceptRequest,
    ) -> Result<(), Error> {
        self.PrepareAccept(sessionId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareFork(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsForkRequest,
    ) -> Result<IndexedRequest<GenLiveSessionForkResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/live/sessions/{session_id}/fork",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &["transport", "session"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Fork(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsForkRequest,
    ) -> Result<GenLiveSessionForkResponse, Error> {
        self.PrepareFork(sessionId, params)?.Send(self.client).await
    }
    pub fn PrepareHangup(&self, sessionId: &str) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/live/sessions/{session_id}/hangup",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Hangup(&self, sessionId: &str) -> Result<(), Error> {
        self.PrepareHangup(sessionId)?.Send(self.client).await
    }
    pub fn PrepareRefer(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsReferRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/live/sessions/{session_id}/refer",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &["target_uri"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Refer(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsReferRequest,
    ) -> Result<(), Error> {
        self.PrepareRefer(sessionId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareReject(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsRejectRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/live/sessions/{session_id}/reject",
                pathArgs: &[("session_id", sessionId)],
                fixedQuery: &[],
                bodyKeys: &["status_code"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Reject(
        &self,
        sessionId: &str,
        params: &GenLiveSessionsRejectRequest,
    ) -> Result<(), Error> {
        self.PrepareReject(sessionId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenRealtimeResource<'a> {
    pub fn Calls(&self) -> GenRealtimeCallsResource<'a> {
        GenRealtimeCallsResource {
            client: self.client,
        }
    }
    pub fn ClientSecrets(&self) -> GenRealtimeClientSecretsResource<'a> {
        GenRealtimeClientSecretsResource {
            client: self.client,
        }
    }
    pub fn Translations(&self) -> GenRealtimeTranslationsResource<'a> {
        GenRealtimeTranslationsResource {
            client: self.client,
        }
    }
}

impl<'a> GenRealtimeCallsResource<'a> {
    pub fn PrepareAccept(
        &self,
        callId: &str,
        params: &GenRealtimeCallsAcceptRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/realtime/calls/{call_id}/accept",
                pathArgs: &[("call_id", callId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "model",
                    "type",
                    "audio",
                    "include",
                    "instructions",
                    "max_output_tokens",
                    "output_modalities",
                    "parallel_tool_calls",
                    "prompt",
                    "reasoning",
                    "tool_choice",
                    "tools",
                    "tracing",
                    "truncation",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Accept(
        &self,
        callId: &str,
        params: &GenRealtimeCallsAcceptRequest,
    ) -> Result<(), Error> {
        self.PrepareAccept(callId, params)?.Send(self.client).await
    }
    pub fn PrepareHangup(&self, callId: &str) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/realtime/calls/{call_id}/hangup",
                pathArgs: &[("call_id", callId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Hangup(&self, callId: &str) -> Result<(), Error> {
        self.PrepareHangup(callId)?.Send(self.client).await
    }
    pub fn PrepareRefer(
        &self,
        callId: &str,
        params: &GenRealtimeCallsReferRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/realtime/calls/{call_id}/refer",
                pathArgs: &[("call_id", callId)],
                fixedQuery: &[],
                bodyKeys: &["target_uri"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Refer(
        &self,
        callId: &str,
        params: &GenRealtimeCallsReferRequest,
    ) -> Result<(), Error> {
        self.PrepareRefer(callId, params)?.Send(self.client).await
    }
    pub fn PrepareReject(
        &self,
        callId: &str,
        params: &GenRealtimeCallsRejectRequest,
    ) -> Result<IndexedRequest<()>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/realtime/calls/{call_id}/reject",
                pathArgs: &[("call_id", callId)],
                fixedQuery: &[],
                bodyKeys: &["status_code"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(|plan| plan.FixedAccept("*/*"))
    }
    pub async fn Reject(
        &self,
        callId: &str,
        params: &GenRealtimeCallsRejectRequest,
    ) -> Result<(), Error> {
        self.PrepareReject(callId, params)?.Send(self.client).await
    }
}

impl<'a> GenRealtimeClientSecretsResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenRealtimeClientSecretsCreateRequest,
    ) -> Result<IndexedRequest<GenRealtimeClientSecretCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/realtime/client_secrets",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["expires_after", "session"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenRealtimeClientSecretsCreateRequest,
    ) -> Result<GenRealtimeClientSecretCreateResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
}

impl<'a> GenRealtimeTranslationsResource<'a> {
    pub fn ClientSecrets(&self) -> GenRealtimeTranslationsClientSecretsResource<'a> {
        GenRealtimeTranslationsClientSecretsResource {
            client: self.client,
        }
    }
}

impl<'a> GenRealtimeTranslationsClientSecretsResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenRealtimeTranslationsClientSecretsCreateRequest,
    ) -> Result<IndexedRequest<GenRealtimeRealtimeTranslationClientSecretCreateResponse>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/realtime/translations/client_secrets",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["session", "expires_after"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenRealtimeTranslationsClientSecretsCreateRequest,
    ) -> Result<GenRealtimeRealtimeTranslationClientSecretCreateResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
}

impl<'a> GenSkillsResource<'a> {
    pub fn Versions(&self) -> GenSkillsVersionsResource<'a> {
        GenSkillsVersionsResource {
            client: self.client,
        }
    }
    pub fn PrepareDelete(&self, skillId: &str) -> Result<IndexedRequest<GenDeletedSkill>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/skills/{skill_id}",
                pathArgs: &[("skill_id", skillId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Delete(&self, skillId: &str) -> Result<GenDeletedSkill, Error> {
        self.PrepareDelete(skillId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenSkillsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenSkill, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/skills",
                pathArgs: &[],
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
        params: &GenSkillsListRequest,
    ) -> Result<IndexedPage<GenSkill, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(&self, skillId: &str) -> Result<IndexedRequest<GenSkill>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/skills/{skill_id}",
                pathArgs: &[("skill_id", skillId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Retrieve(&self, skillId: &str) -> Result<GenSkill, Error> {
        self.PrepareRetrieve(skillId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        skillId: &str,
        params: &GenSkillsUpdateRequest,
    ) -> Result<IndexedRequest<GenSkill>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/skills/{skill_id}",
                pathArgs: &[("skill_id", skillId)],
                fixedQuery: &[],
                bodyKeys: &["default_version"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Update(
        &self,
        skillId: &str,
        params: &GenSkillsUpdateRequest,
    ) -> Result<GenSkill, Error> {
        self.PrepareUpdate(skillId, params)?.Send(self.client).await
    }
}

impl<'a> GenSkillsVersionsResource<'a> {
    pub fn PrepareDelete(
        &self,
        skillId: &str,
        version: &str,
    ) -> Result<IndexedRequest<GenSkillsDeletedSkillVersion>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/skills/{skill_id}/versions/{version}",
                pathArgs: &[("skill_id", skillId), ("version", version)],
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
        skillId: &str,
        version: &str,
    ) -> Result<GenSkillsDeletedSkillVersion, Error> {
        self.PrepareDelete(skillId, version)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        skillId: &str,
        params: &GenSkillsVersionsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenSkillsSkillVersion, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/skills/{skill_id}/versions",
                pathArgs: &[("skill_id", skillId)],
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
        skillId: &str,
        params: &GenSkillsVersionsListRequest,
    ) -> Result<IndexedPage<GenSkillsSkillVersion, false>, Error> {
        self.PrepareList(skillId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        skillId: &str,
        version: &str,
    ) -> Result<IndexedRequest<GenSkillsSkillVersion>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/skills/{skill_id}/versions/{version}",
                pathArgs: &[("skill_id", skillId), ("version", version)],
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
        skillId: &str,
        version: &str,
    ) -> Result<GenSkillsSkillVersion, Error> {
        self.PrepareRetrieve(skillId, version)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenVideosResource<'a> {
    pub fn PrepareDelete(
        &self,
        videoId: &str,
    ) -> Result<IndexedRequest<GenVideoDeleteResponse>, Error> {
        self.client.PrepareDeprecated("client.videos.delete", || {
            let values = serde_json::json!({});
            PrepareIndexed(
                IndexedRoute {
                    method: Method::DELETE,
                    path: "/videos/{video_id}",
                    pathArgs: &[("video_id", videoId)],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &[],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn Delete(&self, videoId: &str) -> Result<GenVideoDeleteResponse, Error> {
        self.PrepareDelete(videoId)?.Send(self.client).await
    }
    pub fn PrepareGetCharacter(
        &self,
        characterId: &str,
    ) -> Result<IndexedRequest<GenVideoGetCharacterResponse>, Error> {
        self.client
            .PrepareDeprecated("client.videos.get_character", || {
                let values = serde_json::json!({});
                PrepareIndexed(
                    IndexedRoute {
                        method: Method::GET,
                        path: "/videos/characters/{character_id}",
                        pathArgs: &[("character_id", characterId)],
                        fixedQuery: &[],
                        bodyKeys: &[],
                        queryKeys: &[],
                        betaKey: None,
                    },
                    values,
                )
            })
    }
    pub async fn GetCharacter(
        &self,
        characterId: &str,
    ) -> Result<GenVideoGetCharacterResponse, Error> {
        self.PrepareGetCharacter(characterId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        params: &GenVideosListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenVideo, true>>, Error> {
        self.client.PrepareDeprecated("client.videos.list", || {
            let values = serde_json::to_value(params)?;
            PrepareIndexed(
                IndexedRoute {
                    method: Method::GET,
                    path: "/videos",
                    pathArgs: &[],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &["after", "limit", "order"],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn List(
        &self,
        params: &GenVideosListRequest,
    ) -> Result<IndexedPage<GenVideo, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRemix(
        &self,
        videoId: &str,
        params: &GenVideosRemixRequest,
    ) -> Result<IndexedRequest<GenVideo>, Error> {
        self.client.PrepareDeprecated("client.videos.remix", || {
            let values = serde_json::to_value(params)?;
            PrepareIndexed(
                IndexedRoute {
                    method: Method::POST,
                    path: "/videos/{video_id}/remix",
                    pathArgs: &[("video_id", videoId)],
                    fixedQuery: &[],
                    bodyKeys: &["prompt"],
                    queryKeys: &[],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn Remix(
        &self,
        videoId: &str,
        params: &GenVideosRemixRequest,
    ) -> Result<GenVideo, Error> {
        self.PrepareRemix(videoId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(&self, videoId: &str) -> Result<IndexedRequest<GenVideo>, Error> {
        self.client.PrepareDeprecated("client.videos.retrieve", || {
            let values = serde_json::json!({});
            PrepareIndexed(
                IndexedRoute {
                    method: Method::GET,
                    path: "/videos/{video_id}",
                    pathArgs: &[("video_id", videoId)],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &[],
                    betaKey: None,
                },
                values,
            )
        })
    }
    pub async fn Retrieve(&self, videoId: &str) -> Result<GenVideo, Error> {
        self.PrepareRetrieve(videoId)?.Send(self.client).await
    }
}

impl<'a> GenWebhooksResource<'a> {
    pub fn EventTypes(&self) -> GenWebhooksEventTypesResource<'a> {
        GenWebhooksEventTypesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenWebhooksCreateRequest,
    ) -> Result<IndexedRequest<GenWebhooksWebhookEndpointWithSecret>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/webhook_endpoints",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["event_types", "name", "url"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Create(
        &self,
        params: &GenWebhooksCreateRequest,
    ) -> Result<GenWebhooksWebhookEndpointWithSecret, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        webhookEndpointId: &str,
    ) -> Result<IndexedRequest<GenWebhooksDeletedWebhookEndpoint>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/webhook_endpoints/{webhook_endpoint_id}",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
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
        webhookEndpointId: &str,
    ) -> Result<GenWebhooksDeletedWebhookEndpoint, Error> {
        self.PrepareDelete(webhookEndpointId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        params: &GenWebhooksListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenWebhooksWebhookEndpoint, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/webhook_endpoints",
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
        params: &GenWebhooksListRequest,
    ) -> Result<IndexedPage<GenWebhooksWebhookEndpoint, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        webhookEndpointId: &str,
    ) -> Result<IndexedRequest<GenWebhooksWebhookEndpoint>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/webhook_endpoints/{webhook_endpoint_id}",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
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
        webhookEndpointId: &str,
    ) -> Result<GenWebhooksWebhookEndpoint, Error> {
        self.PrepareRetrieve(webhookEndpointId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRotateSecret(
        &self,
        webhookEndpointId: &str,
        params: &GenWebhooksRotateSecretRequest,
    ) -> Result<IndexedRequest<GenWebhooksWebhookEndpointWithSecret>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/webhook_endpoints/{webhook_endpoint_id}/rotate_secret",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &["keep_old_secret_active_for_24_hours"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn RotateSecret(
        &self,
        webhookEndpointId: &str,
        params: &GenWebhooksRotateSecretRequest,
    ) -> Result<GenWebhooksWebhookEndpointWithSecret, Error> {
        self.PrepareRotateSecret(webhookEndpointId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareTest(
        &self,
        webhookEndpointId: &str,
        params: &GenWebhooksTestRequest,
    ) -> Result<IndexedRequest<GenWebhooksWebhookEndpointTestResult>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/webhook_endpoints/{webhook_endpoint_id}/test",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &["event_type"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Test(
        &self,
        webhookEndpointId: &str,
        params: &GenWebhooksTestRequest,
    ) -> Result<GenWebhooksWebhookEndpointTestResult, Error> {
        self.PrepareTest(webhookEndpointId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        webhookEndpointId: &str,
        params: &GenWebhooksUpdateRequest,
    ) -> Result<IndexedRequest<GenWebhooksWebhookEndpoint>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/webhook_endpoints/{webhook_endpoint_id}",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &["event_types", "name", "url"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn Update(
        &self,
        webhookEndpointId: &str,
        params: &GenWebhooksUpdateRequest,
    ) -> Result<GenWebhooksWebhookEndpoint, Error> {
        self.PrepareUpdate(webhookEndpointId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenWebhooksEventTypesResource<'a> {
    pub fn PrepareList(&self) -> Result<IndexedRequest<GenWebhooksWebhookEventTypeList>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/webhook_event_types",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
    }
    pub async fn List(&self) -> Result<GenWebhooksWebhookEventTypeList, Error> {
        self.PrepareList()?.Send(self.client).await
    }
}

impl std::fmt::Debug for GenBetaAgentDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningParamEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningParamEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningParamSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningParamSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAgentServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAgentServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpirationAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpirationAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpirationParamAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpirationParamAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionReviewLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionReviewLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentTextParamVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentTextParamVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentTextVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentTextVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnceTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodicTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodicTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocationObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsAutomationInvocationObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocationSkipReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsAutomationInvocationSkipReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocationStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsAutomationInvocationStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsCreateRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsCreateRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsInvocationsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsInvocationsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsCreateRequestServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsCreateRequestServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentCreateParamsEnvironmentNetworkAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentCreateParamsEnvironmentNetworkAccessLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentCreateParamsEnvironmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentCreateParamsEnvironmentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentInfoObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentInfoObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentInfoStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentInfoStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentInfoTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentInfoTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentFileObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentFileObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplateDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplateDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplateNetworkAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplateNetworkAccessLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplateObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplateObjectLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileIDTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileIDTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInlineTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInlineTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsFilesCreateRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsFilesCreateRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsFilesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsFilesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsListRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsListRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateCreateParamsNetworkAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateCreateParamsNetworkAccessLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateUpdateParamsNetworkAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateUpdateParamsNetworkAccessLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplatesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplatesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsOneTimeAutomationObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsOneTimeAutomationObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsOneTimeAutomationPauseReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsOneTimeAutomationPauseReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsOneTimeAutomationStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsOneTimeAutomationStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsOneTimeAutomationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsOneTimeAutomationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsPeriodicAutomationObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsPeriodicAutomationObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsPeriodicAutomationPauseReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsPeriodicAutomationPauseReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsPeriodicAutomationStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsPeriodicAutomationStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsPeriodicAutomationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsPeriodicAutomationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsAccessProgramsCyberLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsAgentObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsAgentObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsAgentServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsAgentServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsAccessProgramsCyberLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsAccessProgramsCyberLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsAgentReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsAgentReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsAgentServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsAgentServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsArtifactsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsArtifactsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsCreateRequestReviewLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsCreateRequestReviewLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsItemsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsItemsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsOutcomeEvaluationStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsOutcomeEvaluationStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsOutcomeEvaluationVerdictLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsOutcomeEvaluationVerdictLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsOutcomeEvaluationsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsOutcomeEvaluationsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSessionArtifactDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSessionArtifactDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSessionArtifactObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSessionArtifactObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSessionTraceObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSessionTraceObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsItemsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsItemsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsTurnsItemsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsTurnsItemsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsTurnsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsTurnsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTracesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTracesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnsItemsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnsItemsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsUpdateRequestReviewLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsUpdateRequestReviewLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsUpdateRequestServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsUpdateRequestServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantResponseFormatArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantResponseFormatArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsCreateRequestReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsCreateRequestReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsCreateRequestResponseFormatArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsCreateRequestResponseFormatArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsUpdateRequestReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsUpdateRequestReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsUpdateRequestResponseFormatArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsUpdateRequestResponseFormatArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadAssistantMessageItemObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadAssistantMessageItemObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadAssistantMessageItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadAssistantMessageItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadUserMessageItemObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadUserMessageItemObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadUserMessageItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadUserMessageItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitWidgetItemObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitWidgetItemObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitWidgetItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitWidgetItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionExpiresAfterParamAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionExpiresAfterParamAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallStatusLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCallTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroupTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitTaskObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitTaskObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitTaskTaskTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitTaskTaskTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitTaskTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitTaskTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadsListItemsRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadsListItemsRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedPluginParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedPluginParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedPluginTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedPluginTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaSessionTurnErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSessionTurnErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaSubagentObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSubagentObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaSubagentStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSubagentStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateAndRunParamsTruncationStrategyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateAndRunParamsTruncationStrategyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateParamsMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateParamsMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsCreateAndRunRequestResponseFormatArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsCreateAndRunRequestResponseFormatArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsCreateAndRunRequestToolChoiceArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsCreateAndRunRequestToolChoiceArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageIncompleteDetailsReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageIncompleteDetailsReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesCreateRequestRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesCreateRequestRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunCreateParamsAdditionalMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunCreateParamsAdditionalMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunCreateParamsTruncationStrategyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunCreateParamsTruncationStrategyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunIncompleteDetailsReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunIncompleteDetailsReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunLastErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunLastErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunRequiredActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunRequiredActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunResponseFormatArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunResponseFormatArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunToolChoiceArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunToolChoiceArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunTruncationStrategyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunTruncationStrategyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCreateRequestReasoningEffortValueLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCreateRequestReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCreateRequestResponseFormatArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCreateRequestResponseFormatArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCreateRequestToolChoiceArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCreateRequestToolChoiceArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepLastErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepLastErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsStepsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsStepsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateParamsExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateParamsExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateResponseExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateResponseExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateResponseMemoryLimitLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateResponseMemoryLimitLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateResponseNetworkPolicyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateResponseNetworkPolicyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerListResponseExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerListResponseExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerListResponseMemoryLimitLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerListResponseMemoryLimitLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerListResponseNetworkPolicyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerListResponseNetworkPolicyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerRetrieveResponseExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerRetrieveResponseExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerRetrieveResponseMemoryLimitLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerRetrieveResponseMemoryLimitLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainerRetrieveResponseNetworkPolicyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerRetrieveResponseNetworkPolicyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainersCreateRequestMemoryLimitLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersCreateRequestMemoryLimitLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainersFileListResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFileListResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainersFileRetrieveResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFileRetrieveResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainersFilesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFilesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenContainersListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenDeletedSkillObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDeletedSkillObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveLiveCreateParamsTransportTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveLiveCreateParamsTransportTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveLiveCreateResponseTransportTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveLiveCreateResponseTransportTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveMediaSessionConfigParamWakePolicyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveMediaSessionConfigParamWakePolicyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveMediaSessionForkConfigParamDelegationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveMediaSessionForkConfigParamDelegationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionAcceptParamsSessionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionAcceptParamsSessionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionForkParamsTransportTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionForkParamsTransportTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionForkResponseTransportTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionForkResponseTransportTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequestIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequestIncludeItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequestMaxOutputTokensArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequestMaxOutputTokensArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequestOutputModalitiesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequestOutputModalitiesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequestTracingArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequestTracingArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequestTruncationArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequestTruncationArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeClientSecretCreateParamsExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeClientSecretCreateParamsExpiresAfterAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeTranslationsClientSecretCreateParamsExpiresAfterAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenRealtimeTranslationsClientSecretCreateParamsExpiresAfterAnchorLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenSkillObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkillsDeletedSkillVersionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsDeletedSkillVersionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkillsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkillsSkillVersionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsSkillVersionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenSkillsVersionsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsVersionsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVideoDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVideoObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVideoSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVideoStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVideosListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideosListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksCreateRequestEventTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksCreateRequestEventTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksDeletedWebhookEndpointObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksDeletedWebhookEndpointObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksTestRequestEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksTestRequestEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksUpdateRequestEventTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksUpdateRequestEventTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointTestResultObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointTestResultObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointWithSecretObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointWithSecretObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEventTypeListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEventTypeListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAutomationRootUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAutomationRootUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionOutcomeInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionOutcomeInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsFilesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsFilesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsCreateRequestInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsCreateRequestInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesCreateRequestContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesCreateRequestContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenDataRootUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDataRootUnion { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequestMaxOutputTokensUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequestMaxOutputTokensUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCompaction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCompaction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCreateParamsCompaction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCreateParamsCompaction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCreateParamsExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCreateParamsExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSession { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAgentCompaction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAgentCompaction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAgentExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAgentExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpiration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpiration { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpirationParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpirationParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionOutcome {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionOutcome { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSpendControl {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSpendControl { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentText { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentTextParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentTextParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentUpdateParamsCompaction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentUpdateParamsCompaction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentUpdateParamsExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentUpdateParamsExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnce {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationCreateParamsCreateAutomationParamsOnce { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodic {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationCreateParamsCreateAutomationParamsPeriodic { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsAutomationInvocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocationError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsAutomationInvocationError { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentCreateParamsEnvironment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentCreateParamsEnvironment { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentCreateParamsEnvironmentDesktop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentCreateParamsEnvironmentDesktop { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentCreateParamsEnvironmentNetwork {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentCreateParamsEnvironmentNetwork { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentCreateParamsEnvironmentPackages {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentCreateParamsEnvironmentPackages { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentInfo {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentInfo { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentFile { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplate { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplateDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplateDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplateDesktop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplateDesktop { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplateNetwork {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplateNetwork { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsEnvironmentTemplatePackages {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsEnvironmentTemplatePackages { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileID {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamFileID { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInline {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsEnvironmentsFileCreateParamsHostedEnvironmentFileParamInline { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateCreateParamsDesktop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateCreateParamsDesktop { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateCreateParamsNetwork {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateCreateParamsNetwork { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateCreateParamsPackages {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateCreateParamsPackages { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateUpdateParamsDesktop {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateUpdateParamsDesktop { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateUpdateParamsNetwork {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateUpdateParamsNetwork { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplateUpdateParamsPackages {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplateUpdateParamsPackages { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStore {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStore { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStoreDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStoreDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStore {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStore { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresMemoryNote {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresMemoryNote { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresMemoryNoteDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresMemoryNoteDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresMemoryNoteMetadata {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresMemoryNoteMetadata { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsOneTimeAutomation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsOneTimeAutomation { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsPeriodicAutomation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsPeriodicAutomation { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsAccessPrograms {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsAccessPrograms { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsAgentCompaction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsAgentCompaction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsAgentExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsAgentExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsSpendControl {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsSpendControl { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionCreateParamsStreamOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionCreateParamsStreamOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsAccessPrograms {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsAccessPrograms { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsAgent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsAgentReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsAgentReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionUpdateParamsSpendControl {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionUpdateParamsSpendControl { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsOutcomeEvaluation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsOutcomeEvaluation { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsOutcomeEvaluationError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsOutcomeEvaluationError { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSessionArtifact {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSessionArtifact { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSessionArtifactDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSessionArtifactDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSessionTrace {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSessionTrace { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurn {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurn { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVault {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVault { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredential {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredential { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistant {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistant { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantCreateParamsToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantCreateParamsToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantCreateParamsToolResourcesCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantCreateParamsToolResourcesCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantCreateParamsToolResourcesFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantCreateParamsToolResourcesFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantToolResourcesCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantToolResourcesCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantToolResourcesFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantToolResourcesFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantUpdateParamsToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantUpdateParamsToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantUpdateParamsToolResourcesCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantUpdateParamsToolResourcesCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantUpdateParamsToolResourcesFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantUpdateParamsToolResourcesFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatKitWorkflow {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatKitWorkflow { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThread {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThread { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadAssistantMessageItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadAssistantMessageItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadUserMessageItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadUserMessageItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitWidgetItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitWidgetItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSession { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionAutomaticThreadTitling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionAutomaticThreadTitling { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionChatKitConfiguration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionChatKitConfiguration { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionChatKitConfigurationParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionChatKitConfigurationParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionChatkitConfigurationParamAutomaticThreadTitling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaChatkitChatSessionChatkitConfigurationParamAutomaticThreadTitling { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionChatkitConfigurationParamFileUpload {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionChatkitConfigurationParamFileUpload { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionChatkitConfigurationParamHistory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionChatkitConfigurationParamHistory { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionExpiresAfterParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionExpiresAfterParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionFileUpload {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionFileUpload { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionHistory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionHistory { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionRateLimits {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionRateLimits { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionRateLimitsParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionRateLimitsParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionWorkflowParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionWorkflowParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatSessionWorkflowParamTracing {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatSessionWorkflowParamTracing { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitClientToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitTask {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitTask { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroup {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatkitThreadItemListDataChatKitTaskGroup { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitWorkflowTracing {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitWorkflowTracing { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedPlugin {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedPlugin { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedPluginParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedPluginParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaMultiAgentConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMultiAgentConfig { .. }")
    }
}
impl std::fmt::Debug for GenBetaMultiAgentConfigParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMultiAgentConfigParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaSessionTurnError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSessionTurnError { .. }")
    }
}
impl std::fmt::Debug for GenBetaSetupCommandParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSetupCommandParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaSubagent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSubagent { .. }")
    }
}
impl std::fmt::Debug for GenBetaThread {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThread { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateAndRunParamsThread {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateAndRunParamsThread { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateAndRunParamsThreadToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateAndRunParamsThreadToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateAndRunParamsToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateAndRunParamsToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateAndRunParamsToolResourcesCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateAndRunParamsToolResourcesCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateAndRunParamsToolResourcesFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateAndRunParamsToolResourcesFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateAndRunParamsTruncationStrategy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateAndRunParamsTruncationStrategy { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateParamsMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateParamsMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateParamsToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateParamsToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateParamsToolResourcesCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateParamsToolResourcesCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadCreateParamsToolResourcesFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadCreateParamsToolResourcesFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadToolResourcesCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadToolResourcesCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadToolResourcesFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadToolResourcesFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadUpdateParamsToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadUpdateParamsToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadUpdateParamsToolResourcesCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadUpdateParamsToolResourcesCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadUpdateParamsToolResourcesFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadUpdateParamsToolResourcesFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageAttachment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageAttachment { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageCreateParamsAttachment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageCreateParamsAttachment { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageDeleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageIncompleteDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageIncompleteDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRun {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRun { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunCreateParamsAdditionalMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunCreateParamsAdditionalMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunCreateParamsTruncationStrategy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunCreateParamsTruncationStrategy { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunIncompleteDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunIncompleteDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunLastError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunLastError { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunRequiredAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunRequiredAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunRequiredActionSubmitToolOutputs {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunRequiredActionSubmitToolOutputs { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunSubmitToolOutputsParamsToolOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunSubmitToolOutputsParamsToolOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunTruncationStrategy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunTruncationStrategy { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStep {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStep { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepLastError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepLastError { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaTokenUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTokenUsage { .. }")
    }
}
impl std::fmt::Debug for GenBetaTokenUsageInputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTokenUsageInputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaTokenUsageOutputTokensDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTokenUsageOutputTokensDetails { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateParamsExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateParamsExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateResponseExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateResponseExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenContainerCreateResponseNetworkPolicy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerCreateResponseNetworkPolicy { .. }")
    }
}
impl std::fmt::Debug for GenContainerListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerListResponse { .. }")
    }
}
impl std::fmt::Debug for GenContainerListResponseExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerListResponseExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenContainerListResponseNetworkPolicy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerListResponseNetworkPolicy { .. }")
    }
}
impl std::fmt::Debug for GenContainerRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenContainerRetrieveResponseExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerRetrieveResponseExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenContainerRetrieveResponseNetworkPolicy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainerRetrieveResponseNetworkPolicy { .. }")
    }
}
impl std::fmt::Debug for GenContainersFileListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFileListResponse { .. }")
    }
}
impl std::fmt::Debug for GenContainersFileRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFileRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenDeletedSkill {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDeletedSkill { .. }")
    }
}
impl std::fmt::Debug for GenLiveClientConfigParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveClientConfigParam { .. }")
    }
}
impl std::fmt::Debug for GenLiveLiveCreateParamsTransport {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveLiveCreateParamsTransport { .. }")
    }
}
impl std::fmt::Debug for GenLiveLiveCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveLiveCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenLiveLiveCreateResponseSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveLiveCreateResponseSession { .. }")
    }
}
impl std::fmt::Debug for GenLiveLiveCreateResponseTransport {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveLiveCreateResponseTransport { .. }")
    }
}
impl std::fmt::Debug for GenLiveMediaSessionConfigParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveMediaSessionConfigParam { .. }")
    }
}
impl std::fmt::Debug for GenLiveMediaSessionConfigParamAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveMediaSessionConfigParamAudio { .. }")
    }
}
impl std::fmt::Debug for GenLiveMediaSessionConfigParamWakePolicy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveMediaSessionConfigParamWakePolicy { .. }")
    }
}
impl std::fmt::Debug for GenLiveMediaSessionForkConfigParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveMediaSessionForkConfigParam { .. }")
    }
}
impl std::fmt::Debug for GenLiveMediaSessionForkConfigParamDelegation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveMediaSessionForkConfigParamDelegation { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionAcceptParamsSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionAcceptParamsSession { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionAcceptParamsSessionAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionAcceptParamsSessionAudio { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionForkParamsTransport {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionForkParamsTransport { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionForkResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionForkResponse { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionForkResponseSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionForkResponseSession { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionForkResponseTransport {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionForkResponseTransport { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeClientSecretCreateParamsExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeClientSecretCreateParamsExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeClientSecretCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeClientSecretCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfigInputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfigInputParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfigOutputParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfigOutputParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeAudioConfigParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeAudioConfigParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeReasoningParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeReasoningParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationClientSecretCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationClientSecretCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSession { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionAudio { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCreateRequestParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCreateRequestParam { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeRealtimeTranslationSessionCreateRequestParamAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeRealtimeTranslationSessionCreateRequestParamAudio { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeTranslationsClientSecretCreateParamsExpiresAfter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeTranslationsClientSecretCreateParamsExpiresAfter { .. }")
    }
}
impl std::fmt::Debug for GenResponsesResponsePromptParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenResponsesResponsePromptParam { .. }")
    }
}
impl std::fmt::Debug for GenSkill {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkill { .. }")
    }
}
impl std::fmt::Debug for GenSkillsDeletedSkillVersion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsDeletedSkillVersion { .. }")
    }
}
impl std::fmt::Debug for GenSkillsSkillVersion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsSkillVersion { .. }")
    }
}
impl std::fmt::Debug for GenVideo {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideo { .. }")
    }
}
impl std::fmt::Debug for GenVideoCreateError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoCreateError { .. }")
    }
}
impl std::fmt::Debug for GenVideoCreateErrorMisalignment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoCreateErrorMisalignment { .. }")
    }
}
impl std::fmt::Debug for GenVideoDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenVideoGetCharacterResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideoGetCharacterResponse { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksDeletedWebhookEndpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksDeletedWebhookEndpoint { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpoint { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointTestResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointTestResult { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointWithSecret {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointWithSecret { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEventTypeList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEventTypeList { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsInvocationsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsInvocationsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsInvocationsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsInvocationsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsInvocationsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsInvocationsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsPauseRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsPauseRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsResumeRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsResumeRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsFilesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsFilesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplatesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplatesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplatesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplatesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplatesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplatesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplatesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplatesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsEnvironmentsTemplatesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsEnvironmentsTemplatesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStoresCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStoresCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStoresDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStoresDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStoresListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStoresListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStoresRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStoresRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStoresSessionsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStoresSessionsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsHistoryStoresUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsHistoryStoresUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresNotesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresNotesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresNotesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresNotesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresNotesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresNotesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresNotesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresNotesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresNotesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresNotesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsMemoryStoresUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsMemoryStoresUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsArtifactsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsArtifactsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsArtifactsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsArtifactsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsArtifactsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsArtifactsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsEventsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsEventsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsItemsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsItemsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsOutcomeEvaluationsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsOutcomeEvaluationsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsOutcomeEvaluationsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsOutcomeEvaluationsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsItemsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsItemsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsTurnsItemsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsTurnsItemsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsTurnsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsTurnsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsSubagentsTurnsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsSubagentsTurnsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTracesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTracesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnsItemsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnsItemsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitSessionsCancelRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitSessionsCancelRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitSessionsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitSessionsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadsListItemsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadsListItemsRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitThreadsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitThreadsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsCreateAndRunRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsCreateAndRunRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessagesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessagesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCancelRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCancelRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsStepsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsStepsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsStepsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsStepsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsSubmitToolOutputsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsSubmitToolOutputsRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenContainersCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenContainersDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenContainersFilesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFilesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenContainersFilesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFilesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenContainersFilesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersFilesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenContainersListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersListRequest { .. }")
    }
}
impl std::fmt::Debug for GenContainersRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenContainersRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenLiveCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionsAcceptRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionsAcceptRequest { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionsForkRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionsForkRequest { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionsHangupRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionsHangupRequest { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionsReferRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionsReferRequest { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionsRejectRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionsRejectRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsAcceptRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsAcceptRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsHangupRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsHangupRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsReferRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsReferRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeCallsRejectRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeCallsRejectRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeClientSecretsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeClientSecretsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenRealtimeTranslationsClientSecretsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenRealtimeTranslationsClientSecretsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenSkillsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenSkillsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenSkillsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenSkillsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenSkillsVersionsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsVersionsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenSkillsVersionsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsVersionsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenSkillsVersionsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSkillsVersionsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenVideosDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideosDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenVideosGetCharacterRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideosGetCharacterRequest { .. }")
    }
}
impl std::fmt::Debug for GenVideosListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideosListRequest { .. }")
    }
}
impl std::fmt::Debug for GenVideosRemixRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideosRemixRequest { .. }")
    }
}
impl std::fmt::Debug for GenVideosRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVideosRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksEventTypesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksEventTypesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksListRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksRotateSecretRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksRotateSecretRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksTestRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksTestRequest { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksUpdateRequest { .. }")
    }
}
