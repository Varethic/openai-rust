// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use crate::Omittable;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentBrowserAuthenticationCancelParamActionLiteral {
    #[serde(rename = "cancel")]
    Cancel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentBrowserAuthenticationCancelParamTypeLiteral {
    #[serde(rename = "browser_authentication")]
    BrowserAuthentication,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentBrowserAuthenticationSubmitParamActionLiteral {
    #[serde(rename = "submit")]
    Submit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentBrowserAuthenticationSubmitParamTypeLiteral {
    #[serde(rename = "browser_authentication")]
    BrowserAuthentication,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentBrowserOriginAccessParamDecisionLiteral {
    #[serde(rename = "approve")]
    Approve,
    #[serde(rename = "deny")]
    Deny,
    #[serde(rename = "cancel")]
    Cancel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentBrowserOriginAccessParamTypeLiteral {
    #[serde(rename = "browser_origin_access")]
    BrowserOriginAccess,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentCloseSubagentCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentCloseSubagentCallItemTypeLiteral {
    #[serde(rename = "close_subagent_call")]
    CloseSubagentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentCommandExecutionItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentCommandExecutionItemTypeLiteral {
    #[serde(rename = "command_execution")]
    CommandExecution,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentContentEncryptedContentResourceTypeLiteral {
    #[serde(rename = "encrypted_content")]
    EncryptedContent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentCreateSubagentCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentCreateSubagentCallItemTypeLiteral {
    #[serde(rename = "create_subagent_call")]
    CreateSubagentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentFunctionCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentFunctionCallItemTypeLiteral {
    #[serde(rename = "function_call")]
    FunctionCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentInterruptSubagentCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentInterruptSubagentCallItemTypeLiteral {
    #[serde(rename = "interrupt_subagent_call")]
    InterruptSubagentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentMcpCallItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentMcpCallItemTypeLiteral {
    #[serde(rename = "mcp_call")]
    McpCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentOutputCommandExecutionOutputDeltaEventTypeLiteral {
    #[serde(rename = "agent.output.command_execution_output.delta")]
    AgentOutputCommandExecutionOutputDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral {
    #[serde(rename = "browser_authentication")]
    BrowserAuthentication,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceTypeLiteral {
    #[serde(rename = "computer_use_approval_request")]
    ComputerUseApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentOutputItemComputerUseCallItemResourceOutputTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentOutputItemComputerUseCallItemResourceTypeLiteral {
    #[serde(rename = "computer_use_call")]
    ComputerUseCall,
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
pub enum GenBetaAgentReasoningItemTypeLiteral {
    #[serde(rename = "reasoning")]
    Reasoning,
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
pub enum GenBetaAgentResumeSubagentCallItemTypeLiteral {
    #[serde(rename = "resume_subagent_call")]
    ResumeSubagentCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSendSubagentInputCallItemTypeLiteral {
    #[serde(rename = "send_subagent_input_call")]
    SendSubagentInputCall,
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
pub enum GenBetaAgentSessionAssistantMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionAssistantMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionAssistantMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionBudgetConsumedPercentageEventSpendControlCurrencyLiteral {
    #[serde(rename = "usd")]
    Usd,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionBudgetConsumedPercentageEventTypeLiteral {
    #[serde(rename = "agent.session.budget_consumed_percentage")]
    AgentSessionBudgetConsumedPercentage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionBudgetReachedEventTypeLiteral {
    #[serde(rename = "agent.session.budget_reached")]
    AgentSessionBudgetReached,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionCreatedEventTypeLiteral {
    #[serde(rename = "agent.session.created")]
    AgentSessionCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentConnectedEventTypeLiteral {
    #[serde(rename = "agent.session.environment.connected")]
    AgentSessionEnvironmentConnected,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentDisconnectedEventTypeLiteral {
    #[serde(rename = "agent.session.environment.disconnected")]
    AgentSessionEnvironmentDisconnected,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentExpiredEventTypeLiteral {
    #[serde(rename = "agent.session.environment.expired")]
    AgentSessionEnvironmentExpired,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentFailedEventTypeLiteral {
    #[serde(rename = "agent.session.environment.failed")]
    AgentSessionEnvironmentFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentPendingEventTypeLiteral {
    #[serde(rename = "agent.session.environment.pending")]
    AgentSessionEnvironmentPending,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentReadyEventTypeLiteral {
    #[serde(rename = "agent.session.environment.ready")]
    AgentSessionEnvironmentReady,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentResetEventTypeLiteral {
    #[serde(rename = "agent.session.environment.reset")]
    AgentSessionEnvironmentReset,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEnvironmentStateStatusLiteral {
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
pub enum GenBetaAgentSessionEnvironmentSuspendedEventTypeLiteral {
    #[serde(rename = "agent.session.environment.suspended")]
    AgentSessionEnvironmentSuspended,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionErrorEventTypeLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEventSessionEventAgentSessionOutcomeClearedTypeLiteral {
    #[serde(rename = "agent.session.outcome.cleared")]
    AgentSessionOutcomeCleared,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompletedTypeLiteral {
    #[serde(rename = "agent.session.outcome.evaluation.completed")]
    AgentSessionOutcomeEvaluationCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailedTypeLiteral {
    #[serde(rename = "agent.session.outcome.evaluation.failed")]
    AgentSessionOutcomeEvaluationFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeatTypeLiteral {
    #[serde(rename = "agent.session.outcome.evaluation.heartbeat")]
    AgentSessionOutcomeEvaluationHeartbeat,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterruptedTypeLiteral {
    #[serde(rename = "agent.session.outcome.evaluation.interrupted")]
    AgentSessionOutcomeEvaluationInterrupted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStartedTypeLiteral {
    #[serde(rename = "agent.session.outcome.evaluation.started")]
    AgentSessionOutcomeEvaluationStarted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSetTypeLiteral {
    #[serde(rename = "agent.session.outcome.set")]
    AgentSessionOutcomeSet,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionExpirationAnchorLiteral {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionExpiredEventTypeLiteral {
    #[serde(rename = "agent.session.expired")]
    AgentSessionExpired,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionFailedEventTypeLiteral {
    #[serde(rename = "agent.session.failed")]
    AgentSessionFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionIdleEventTypeLiteral {
    #[serde(rename = "agent.session.idle")]
    AgentSessionIdle,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInProgressEventTypeLiteral {
    #[serde(rename = "agent.session.in_progress")]
    AgentSessionInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputMessageParamRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputMessageParamTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancelTypeLiteral {
    #[serde(rename = "agent.session.input.cancel")]
    AgentSessionInputCancel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcomeTypeLiteral {
    #[serde(rename = "agent.session.input.clear_outcome")]
    AgentSessionInputClearOutcome,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResultTypeLiteral
{
    #[serde(rename = "agent.session.input.computer_use_approval_request_result")]
    AgentSessionInputComputerUseApprovalRequestResult,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseDecisionLiteral
{
    #[serde(rename = "approve")]
    Approve,
    #[serde(rename = "deny")]
    Deny,
    #[serde(rename = "cancel")]
    Cancel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseTypeLiteral
{
    #[serde(rename = "mcp_tool_call")]
    McpToolCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultTypeLiteral
{
    #[serde(rename = "agent.session.input.mcp_approval_request_result")]
    AgentSessionInputMcpApprovalRequestResult,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessageTypeLiteral {
    #[serde(rename = "agent.session.input.message")]
    AgentSessionInputMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeTypeLiteral {
    #[serde(rename = "agent.session.input.set_outcome")]
    AgentSessionInputSetOutcome,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResultTypeLiteral {
    #[serde(rename = "agent.session.input.tool_result")]
    AgentSessionInputToolResult,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemAgentMessageItemResourceTypeLiteral {
    #[serde(rename = "agent_message")]
    AgentMessage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral {
    #[serde(rename = "browser_authentication")]
    BrowserAuthentication,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceTypeLiteral {
    #[serde(rename = "computer_use_approval_request")]
    ComputerUseApprovalRequest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResourceTypeLiteral {
    #[serde(rename = "computer_use_approval_request_result")]
    ComputerUseApprovalRequestResult,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemComputerUseCallItemResourceOutputTypeLiteral {
    #[serde(rename = "computer_screenshot")]
    ComputerScreenshot,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemComputerUseCallItemResourceStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemComputerUseCallItemResourceTypeLiteral {
    #[serde(rename = "computer_use_call")]
    ComputerUseCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemFunctionCallOutputItemResourceStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionItemFunctionCallOutputItemResourceTypeLiteral {
    #[serde(rename = "function_call_output")]
    FunctionCallOutput,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionMessageContentMessageContentResourceInputImageTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionMessageContentMessageContentResourceInputTextTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionMessageContentMessageContentResourceOutputTextTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionMessageStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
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
pub enum GenBetaAgentSessionRequiresActionEventTypeLiteral {
    #[serde(rename = "agent.session.requires_action")]
    AgentSessionRequiresAction,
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
pub enum GenBetaAgentSessionSubagentActiveEventTypeLiteral {
    #[serde(rename = "agent.session.subagent.active")]
    AgentSessionSubagentActive,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionSubagentClosedEventTypeLiteral {
    #[serde(rename = "agent.session.subagent.closed")]
    AgentSessionSubagentClosed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionSubagentCreatedEventTypeLiteral {
    #[serde(rename = "agent.session.subagent.created")]
    AgentSessionSubagentCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnCancelledEventTypeLiteral {
    #[serde(rename = "agent.session.turn.cancelled")]
    AgentSessionTurnCancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnCompletedEventTypeLiteral {
    #[serde(rename = "agent.session.turn.completed")]
    AgentSessionTurnCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnContentPartAddedEventTypeLiteral {
    #[serde(rename = "agent.session.turn.content_part.added")]
    AgentSessionTurnContentPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnContentPartDoneEventTypeLiteral {
    #[serde(rename = "agent.session.turn.content_part.done")]
    AgentSessionTurnContentPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnCreatedEventTypeLiteral {
    #[serde(rename = "agent.session.turn.created")]
    AgentSessionTurnCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnFailedEventTypeLiteral {
    #[serde(rename = "agent.session.turn.failed")]
    AgentSessionTurnFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnInProgressEventTypeLiteral {
    #[serde(rename = "agent.session.turn.in_progress")]
    AgentSessionTurnInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnItemAddedEventTypeLiteral {
    #[serde(rename = "agent.session.turn.item.added")]
    AgentSessionTurnItemAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnItemDoneEventTypeLiteral {
    #[serde(rename = "agent.session.turn.item.done")]
    AgentSessionTurnItemDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnOutputTextDeltaEventTypeLiteral {
    #[serde(rename = "agent.session.turn.output_text.delta")]
    AgentSessionTurnOutputTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnOutputTextDoneEventTypeLiteral {
    #[serde(rename = "agent.session.turn.output_text.done")]
    AgentSessionTurnOutputTextDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnReasoningSummaryPartAddedEventTypeLiteral {
    #[serde(rename = "agent.session.turn.reasoning_summary_part.added")]
    AgentSessionTurnReasoningSummaryPartAdded,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnReasoningSummaryPartDoneEventStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnReasoningSummaryPartDoneEventTypeLiteral {
    #[serde(rename = "agent.session.turn.reasoning_summary_part.done")]
    AgentSessionTurnReasoningSummaryPartDone,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnReasoningSummaryTextDeltaEventTypeLiteral {
    #[serde(rename = "agent.session.turn.reasoning_summary_text.delta")]
    AgentSessionTurnReasoningSummaryTextDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentSessionTurnReasoningSummaryTextDoneEventTypeLiteral {
    #[serde(rename = "agent.session.turn.reasoning_summary_text.done")]
    AgentSessionTurnReasoningSummaryTextDone,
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
pub enum GenBetaAgentToolAgentToolResourceAutomationsTypeLiteral {
    #[serde(rename = "automations")]
    Automations,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceComputerUseTypeLiteral {
    #[serde(rename = "computer_use")]
    ComputerUse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceHistoryTypeLiteral {
    #[serde(rename = "history")]
    History,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceMcpConnectionOriginLiteral {
    #[serde(rename = "service")]
    Service,
    #[serde(rename = "environment")]
    Environment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceMemoryTypeLiteral {
    #[serde(rename = "memory")]
    Memory,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceWebSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceWebSearchModeLiteral {
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "cached")]
    Cached,
    #[serde(rename = "live")]
    Live,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolAgentToolResourceWebSearchTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamAutomationsTypeLiteral {
    #[serde(rename = "automations")]
    Automations,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamComputerUseTypeLiteral {
    #[serde(rename = "computer_use")]
    ComputerUse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamHistoryTypeLiteral {
    #[serde(rename = "history")]
    History,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamMcpConnectionOriginLiteral {
    #[serde(rename = "service")]
    Service,
    #[serde(rename = "environment")]
    Environment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamMemoryTypeLiteral {
    #[serde(rename = "memory")]
    Memory,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamToolSearchTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamWebSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamWebSearchModeLiteral {
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "cached")]
    Cached,
    #[serde(rename = "live")]
    Live,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentToolParamAgentToolConfigParamWebSearchTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentWaitForSubagentsCallItemTypeLiteral {
    #[serde(rename = "wait_for_subagents_call")]
    WaitForSubagentsCall,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentWebSearchCallItemTypeLiteral {
    #[serde(rename = "web_search_call")]
    WebSearchCall,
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
pub enum GenBetaAssistantStreamEventErrorEventEventLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadCreatedEventLiteral {
    #[serde(rename = "thread.created")]
    ThreadCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadMessageCompletedEventLiteral {
    #[serde(rename = "thread.message.completed")]
    ThreadMessageCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadMessageCreatedEventLiteral {
    #[serde(rename = "thread.message.created")]
    ThreadMessageCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadMessageDeltaEventLiteral {
    #[serde(rename = "thread.message.delta")]
    ThreadMessageDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadMessageInProgressEventLiteral {
    #[serde(rename = "thread.message.in_progress")]
    ThreadMessageInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadMessageIncompleteEventLiteral {
    #[serde(rename = "thread.message.incomplete")]
    ThreadMessageIncomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunCancelledEventLiteral {
    #[serde(rename = "thread.run.cancelled")]
    ThreadRunCancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunCancellingEventLiteral {
    #[serde(rename = "thread.run.cancelling")]
    ThreadRunCancelling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunCompletedEventLiteral {
    #[serde(rename = "thread.run.completed")]
    ThreadRunCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunCreatedEventLiteral {
    #[serde(rename = "thread.run.created")]
    ThreadRunCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunExpiredEventLiteral {
    #[serde(rename = "thread.run.expired")]
    ThreadRunExpired,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunFailedEventLiteral {
    #[serde(rename = "thread.run.failed")]
    ThreadRunFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunInProgressEventLiteral {
    #[serde(rename = "thread.run.in_progress")]
    ThreadRunInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunIncompleteEventLiteral {
    #[serde(rename = "thread.run.incomplete")]
    ThreadRunIncomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunQueuedEventLiteral {
    #[serde(rename = "thread.run.queued")]
    ThreadRunQueued,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunRequiresActionEventLiteral {
    #[serde(rename = "thread.run.requires_action")]
    ThreadRunRequiresAction,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunStepCancelledEventLiteral {
    #[serde(rename = "thread.run.step.cancelled")]
    ThreadRunStepCancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunStepCompletedEventLiteral {
    #[serde(rename = "thread.run.step.completed")]
    ThreadRunStepCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunStepCreatedEventLiteral {
    #[serde(rename = "thread.run.step.created")]
    ThreadRunStepCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunStepDeltaEventLiteral {
    #[serde(rename = "thread.run.step.delta")]
    ThreadRunStepDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunStepExpiredEventLiteral {
    #[serde(rename = "thread.run.step.expired")]
    ThreadRunStepExpired,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunStepFailedEventLiteral {
    #[serde(rename = "thread.run.step.failed")]
    ThreadRunStepFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantStreamEventThreadRunStepInProgressEventLiteral {
    #[serde(rename = "thread.run.step.in_progress")]
    ThreadRunStepInProgress,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAssistantToolChoiceTypeLiteral {
    #[serde(rename = "function")]
    Function,
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
    #[serde(rename = "file_search")]
    FileSearch,
}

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
pub enum GenBetaBetaContainerAutoMemoryLimitLiteral {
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
pub enum GenBetaBetaContainerAutoTypeLiteral {
    #[serde(rename = "container_auto")]
    ContainerAuto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaContainerNetworkPolicyAllowlistTypeLiteral {
    #[serde(rename = "allowlist")]
    Allowlist,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaContainerNetworkPolicyDisabledTypeLiteral {
    #[serde(rename = "disabled")]
    Disabled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaContainerReferenceTypeLiteral {
    #[serde(rename = "container_reference")]
    ContainerReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolAllowedCallersItemLiteral {
    #[serde(rename = "direct")]
    Direct,
    #[serde(rename = "programmatic")]
    Programmatic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolFormatGrammarSyntaxLiteral {
    #[serde(rename = "lark")]
    Lark,
    #[serde(rename = "regex")]
    Regex,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolFormatGrammarTypeLiteral {
    #[serde(rename = "grammar")]
    Grammar,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaCustomToolFormatTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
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
pub enum GenBetaBetaFileSearchToolFiltersComparisonFilterTypeLiteral {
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
pub enum GenBetaBetaFileSearchToolFiltersCompoundFilterTypeLiteral {
    #[serde(rename = "and")]
    And,
    #[serde(rename = "or")]
    Or,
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
pub enum GenBetaBetaInlineSkillSourceMediaTypeLiteral {
    #[serde(rename = "application/zip")]
    ApplicationZip,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaInlineSkillSourceTypeLiteral {
    #[serde(rename = "base64")]
    Base64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaInlineSkillTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaLocalEnvironmentTypeLiteral {
    #[serde(rename = "local")]
    Local,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaMcpToolCallErrorHTTPErrorTypeLiteral {
    #[serde(rename = "http_error")]
    HttpError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaMcpToolCallErrorMcpProtocolErrorTypeLiteral {
    #[serde(rename = "mcp_protocol_error")]
    McpProtocolError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaMcpToolCallErrorMcpToolExecutionErrorTypeLiteral {
    #[serde(rename = "mcp_tool_execution_error")]
    McpToolExecutionError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaMcpToolReferenceTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaBetaNamespaceToolTypeLiteral {
    #[serde(rename = "namespace")]
    Namespace,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaCodeInterpreterToolTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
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
pub enum GenBetaOutputTextTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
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
pub enum GenBetaSummaryTextTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadObjectLiteral {
    #[serde(rename = "thread")]
    Thread,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessageDeltaEventObjectLiteral {
    #[serde(rename = "thread.message.delta")]
    ThreadMessageDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsMessageDeltaRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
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
pub enum GenBetaThreadsRunTruncationStrategyTypeLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "last_messages")]
    LastMessages,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsRunStepDeltaEventObjectLiteral {
    #[serde(rename = "thread.run.step.delta")]
    ThreadRunStepDelta,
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
pub enum GenSharedResponseFormatTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaAgentFunctionCallStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaAgentOutputItemStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "incomplete")]
    Incomplete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaAssistantResponseFormatOptionArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaAssistantToolChoiceOptionArm0Literal {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaBetaImageDetailLiteral {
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
pub enum GenBetaAgentSessionItemFunctionCallOutputItemResourceOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaAgentSessionItemFunctionCallOutputItemResourceOutputUnion {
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
pub enum GenBetaAgentSessionOutcomeInputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaAgentSessionOutcomeInputUnion {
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
pub enum GenBetaBetaContainerAutoNetworkPolicyUnion {
    Alternative1(Box<GenBetaBetaContainerNetworkPolicyDisabled>),
    Alternative2(Box<GenBetaBetaContainerNetworkPolicyAllowlist>),
}

impl<'de> Deserialize<'de> for GenBetaBetaContainerAutoNetworkPolicyUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaContainerNetworkPolicyDisabled>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaContainerNetworkPolicyAllowlist>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaCustomToolFormatUnion {
    Alternative1(Box<GenBetaBetaCustomToolFormatText>),
    Alternative2(Box<GenBetaBetaCustomToolFormatGrammar>),
}

impl<'de> Deserialize<'de> for GenBetaBetaCustomToolFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaCustomToolFormatText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaCustomToolFormatGrammar>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenBetaBetaEasyInputMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenBetaBetaEasyInputMessageContentUnion {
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
pub enum GenBetaBetaFileSearchToolFiltersValueUnion {
    Alternative1(Box<GenBetaBetaFileSearchToolFiltersComparisonFilter>),
    Alternative2(Box<GenBetaBetaFileSearchToolFiltersCompoundFilter>),
}

impl<'de> Deserialize<'de> for GenBetaBetaFileSearchToolFiltersValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaFileSearchToolFiltersComparisonFilter>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaFileSearchToolFiltersCompoundFilter>>(&value)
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
pub enum GenBetaBetaFunctionShellToolEnvironmentValueUnion {
    Alternative1(Box<GenBetaBetaContainerAuto>),
    Alternative2(Box<GenBetaBetaLocalEnvironment>),
    Alternative3(Box<GenBetaBetaContainerReference>),
}

impl<'de> Deserialize<'de> for GenBetaBetaFunctionShellToolEnvironmentValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaContainerAuto>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaLocalEnvironment>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaContainerReference>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentContentUnion {
    Alternative1(Box<GenBetaOutputText>),
    Alternative2(Box<GenBetaAgentContentEncryptedContentResource>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaOutputText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentContentEncryptedContentResource>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentFunctionCallOutputParamUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentFunctionCallOutputParamUnion {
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
pub enum PublicBetaAgentFunctionCallOutputUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentFunctionCallOutputUnion {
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
pub enum PublicBetaAgentOutputItemUnion {
    Alternative1(Box<GenBetaAgentSessionAssistantMessage>),
    Alternative2(Box<GenBetaAgentReasoningItem>),
    Alternative3(Box<GenBetaAgentFunctionCallItem>),
    Alternative4(Box<GenBetaAgentMcpCallItem>),
    Alternative5(Box<GenBetaAgentOutputItemComputerUseCallItemResource>),
    Alternative6(Box<GenBetaAgentOutputItemBrowserAuthenticationRequestItemResource>),
    Alternative7(Box<GenBetaAgentWebSearchCallItem>),
    Alternative8(Box<GenBetaAgentCommandExecutionItem>),
    Alternative9(Box<GenBetaAgentCreateSubagentCallItem>),
    Alternative10(Box<GenBetaAgentSendSubagentInputCallItem>),
    Alternative11(Box<GenBetaAgentResumeSubagentCallItem>),
    Alternative12(Box<GenBetaAgentWaitForSubagentsCallItem>),
    Alternative13(Box<GenBetaAgentInterruptSubagentCallItem>),
    Alternative14(Box<GenBetaAgentCloseSubagentCallItem>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentOutputItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionAssistantMessage>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentReasoningItem>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentFunctionCallItem>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentMcpCallItem>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentOutputItemComputerUseCallItemResource>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentOutputItemBrowserAuthenticationRequestItemResource>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentWebSearchCallItem>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentCommandExecutionItem>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentCreateSubagentCallItem>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSendSubagentInputCallItem>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentResumeSubagentCallItem>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentWaitForSubagentsCallItem>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentInterruptSubagentCallItem>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentCloseSubagentCallItem>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentSessionEventUnion {
    Alternative1(Box<GenBetaAgentSessionErrorEvent>),
    Alternative2(Box<GenBetaAgentSessionBudgetConsumedPercentageEvent>),
    Alternative3(Box<GenBetaAgentSessionEnvironmentReadyEvent>),
    Alternative4(Box<GenBetaAgentSessionEnvironmentSuspendedEvent>),
    Alternative5(Box<GenBetaAgentSessionEnvironmentExpiredEvent>),
    Alternative6(Box<GenBetaAgentSessionEnvironmentResetEvent>),
    Alternative7(Box<GenBetaAgentOutputCommandExecutionOutputDeltaEvent>),
    Alternative8(Box<GenBetaAgentSessionCreatedEvent>),
    Alternative9(Box<GenBetaAgentSessionTurnCreatedEvent>),
    Alternative10(Box<GenBetaAgentSessionTurnInProgressEvent>),
    Alternative11(Box<GenBetaAgentSessionTurnCompletedEvent>),
    Alternative12(Box<GenBetaAgentSessionTurnFailedEvent>),
    Alternative13(Box<GenBetaAgentSessionTurnCancelledEvent>),
    Alternative14(Box<GenBetaAgentSessionTurnItemAddedEvent>),
    Alternative15(Box<GenBetaAgentSessionExpiredEvent>),
    Alternative16(Box<GenBetaAgentSessionIdleEvent>),
    Alternative17(Box<GenBetaAgentSessionBudgetReachedEvent>),
    Alternative18(Box<GenBetaAgentSessionInProgressEvent>),
    Alternative19(Box<GenBetaAgentSessionRequiresActionEvent>),
    Alternative20(Box<GenBetaAgentSessionFailedEvent>),
    Alternative21(Box<GenBetaAgentSessionEnvironmentPendingEvent>),
    Alternative22(Box<GenBetaAgentSessionEnvironmentConnectedEvent>),
    Alternative23(Box<GenBetaAgentSessionEnvironmentDisconnectedEvent>),
    Alternative24(Box<GenBetaAgentSessionEnvironmentFailedEvent>),
    Alternative25(Box<GenBetaAgentSessionSubagentCreatedEvent>),
    Alternative26(Box<GenBetaAgentSessionSubagentActiveEvent>),
    Alternative27(Box<GenBetaAgentSessionSubagentClosedEvent>),
    Alternative28(Box<GenBetaAgentSessionTurnItemDoneEvent>),
    Alternative29(Box<GenBetaAgentSessionTurnContentPartAddedEvent>),
    Alternative30(Box<GenBetaAgentSessionTurnContentPartDoneEvent>),
    Alternative31(Box<GenBetaAgentSessionTurnOutputTextDeltaEvent>),
    Alternative32(Box<GenBetaAgentSessionTurnOutputTextDoneEvent>),
    Alternative33(Box<GenBetaAgentSessionTurnReasoningSummaryPartAddedEvent>),
    Alternative34(Box<GenBetaAgentSessionTurnReasoningSummaryPartDoneEvent>),
    Alternative35(Box<GenBetaAgentSessionTurnReasoningSummaryTextDeltaEvent>),
    Alternative36(Box<GenBetaAgentSessionTurnReasoningSummaryTextDoneEvent>),
    Alternative37(Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSet>),
    Alternative38(Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeCleared>),
    Alternative39(Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStarted>),
    Alternative40(Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeat>),
    Alternative41(Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompleted>),
    Alternative42(Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailed>),
    Alternative43(
        Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterrupted>,
    ),
}

impl<'de> Deserialize<'de> for PublicBetaAgentSessionEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionErrorEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionBudgetConsumedPercentageEvent>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionEnvironmentReadyEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionEnvironmentSuspendedEvent>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionEnvironmentExpiredEvent>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionEnvironmentResetEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentOutputCommandExecutionOutputDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionCreatedEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnCreatedEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnInProgressEvent>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnCompletedEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnFailedEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnCancelledEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnItemAddedEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionExpiredEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionIdleEvent>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionBudgetReachedEvent>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionInProgressEvent>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionRequiresActionEvent>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionFailedEvent>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionEnvironmentPendingEvent>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionEnvironmentConnectedEvent>>(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionEnvironmentDisconnectedEvent>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionEnvironmentFailedEvent>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionSubagentCreatedEvent>>(&value) {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionSubagentActiveEvent>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionSubagentClosedEvent>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnItemDoneEvent>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnContentPartAddedEvent>>(&value)
        {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnContentPartDoneEvent>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnOutputTextDeltaEvent>>(&value) {
            return Ok(Self::Alternative31(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionTurnOutputTextDoneEvent>>(&value) {
            return Ok(Self::Alternative32(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionTurnReasoningSummaryPartAddedEvent>>(&value)
        {
            return Ok(Self::Alternative33(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionTurnReasoningSummaryPartDoneEvent>>(&value)
        {
            return Ok(Self::Alternative34(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionTurnReasoningSummaryTextDeltaEvent>>(&value)
        {
            return Ok(Self::Alternative35(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionTurnReasoningSummaryTextDoneEvent>>(&value)
        {
            return Ok(Self::Alternative36(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSet>>(&value)
        {
            return Ok(Self::Alternative37(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeCleared>,
        >(&value)
        {
            return Ok(Self::Alternative38(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStarted>,
        >(&value)
        {
            return Ok(Self::Alternative39(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeat>,
        >(&value)
        {
            return Ok(Self::Alternative40(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompleted>,
        >(&value)
        {
            return Ok(Self::Alternative41(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailed>,
        >(&value)
        {
            return Ok(Self::Alternative42(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterrupted>,
        >(&value)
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
pub enum PublicBetaAgentSessionInputParamUnion {
    Alternative1(Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcome>),
Alternative2(Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcome>),
Alternative3(Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResult>),
Alternative4(Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResult>),
Alternative5(Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessage>),
Alternative6(Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancel>),
Alternative7(Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResult>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentSessionInputParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcome>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcome>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResult>>(&value){return Ok(Self::Alternative3(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResult>>(&value){return Ok(Self::Alternative4(v));}
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessage>,
        >(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancel>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResult>,
        >(&value)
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
pub enum PublicBetaAgentSessionItemUnion {
    Alternative1(Box<GenBetaAgentSessionMessage>),
    Alternative2(Box<GenBetaAgentReasoningItem>),
    Alternative3(Box<GenBetaAgentFunctionCallItem>),
    Alternative4(Box<GenBetaAgentSessionItemFunctionCallOutputItemResource>),
    Alternative5(Box<GenBetaAgentSessionItemAgentMessageItemResource>),
    Alternative6(Box<GenBetaAgentMcpCallItem>),
    Alternative7(Box<GenBetaAgentSessionItemComputerUseCallItemResource>),
    Alternative8(Box<GenBetaAgentSessionItemBrowserAuthenticationRequestItemResource>),
    Alternative9(Box<GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResource>),
    Alternative10(Box<GenBetaAgentWebSearchCallItem>),
    Alternative11(Box<GenBetaAgentCommandExecutionItem>),
    Alternative12(Box<GenBetaAgentCreateSubagentCallItem>),
    Alternative13(Box<GenBetaAgentSendSubagentInputCallItem>),
    Alternative14(Box<GenBetaAgentResumeSubagentCallItem>),
    Alternative15(Box<GenBetaAgentWaitForSubagentsCallItem>),
    Alternative16(Box<GenBetaAgentInterruptSubagentCallItem>),
    Alternative17(Box<GenBetaAgentCloseSubagentCallItem>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentSessionItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSessionMessage>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentReasoningItem>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentFunctionCallItem>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionItemFunctionCallOutputItemResource>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionItemAgentMessageItemResource>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentMcpCallItem>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentSessionItemComputerUseCallItemResource>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionItemBrowserAuthenticationRequestItemResource>,
        >(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResource>,
        >(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentWebSearchCallItem>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentCommandExecutionItem>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentCreateSubagentCallItem>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentSendSubagentInputCallItem>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentResumeSubagentCallItem>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentWaitForSubagentsCallItem>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentInterruptSubagentCallItem>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentCloseSubagentCallItem>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentSessionMessageContentUnion {
    Alternative1(Box<GenBetaAgentSessionMessageContentMessageContentResourceInputText>),
    Alternative2(Box<GenBetaAgentSessionMessageContentMessageContentResourceInputImage>),
    Alternative3(Box<GenBetaAgentSessionMessageContentMessageContentResourceOutputText>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentSessionMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionMessageContentMessageContentResourceInputText>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionMessageContentMessageContentResourceInputImage>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentSessionMessageContentMessageContentResourceOutputText>,
        >(&value)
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
pub enum PublicBetaAgentToolParamUnion {
    Alternative1(Box<GenBetaAgentToolParamAgentToolConfigParamFunction>),
    Alternative2(Box<GenBetaAgentToolParamAgentToolConfigParamToolSearch>),
    Alternative3(Box<GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCalling>),
    Alternative4(Box<GenBetaAgentToolParamAgentToolConfigParamMcp>),
    Alternative5(Box<GenBetaAgentToolParamAgentToolConfigParamWebSearch>),
    Alternative6(Box<GenBetaAgentToolParamAgentToolConfigParamComputerUse>),
    Alternative7(Box<GenBetaAgentToolParamAgentToolConfigParamAutomations>),
    Alternative8(Box<GenBetaAgentToolParamAgentToolConfigParamMemory>),
    Alternative9(Box<GenBetaAgentToolParamAgentToolConfigParamHistory>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentToolParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamFunction>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamToolSearch>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCalling>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamMcp>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamWebSearch>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamComputerUse>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamAutomations>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamMemory>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolParamAgentToolConfigParamHistory>>(&value)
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
pub enum PublicBetaAgentToolUnion {
    Alternative1(Box<GenBetaAgentToolAgentToolResourceFunction>),
    Alternative2(Box<GenBetaAgentToolAgentToolResourceProgrammaticToolCalling>),
    Alternative3(Box<GenBetaAgentToolAgentToolResourceMcp>),
    Alternative4(Box<GenBetaAgentToolAgentToolResourceWebSearch>),
    Alternative5(Box<GenBetaAgentToolAgentToolResourceComputerUse>),
    Alternative6(Box<GenBetaAgentToolAgentToolResourceAutomations>),
    Alternative7(Box<GenBetaAgentToolAgentToolResourceMemory>),
    Alternative8(Box<GenBetaAgentToolAgentToolResourceHistory>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentToolUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceFunction>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceProgrammaticToolCalling>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceMcp>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceWebSearch>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceComputerUse>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceAutomations>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceMemory>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentToolAgentToolResourceHistory>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAssistantResponseFormatOptionUnion {
    Alternative1(PublicBetaAssistantResponseFormatOptionArm0Literal),
    Alternative2(Box<GenSharedResponseFormatText>),
    Alternative3(Box<GenSharedResponseFormatJSONObject>),
    Alternative4(Box<GenSharedResponseFormatJSONSchema>),
}

impl<'de> Deserialize<'de> for PublicBetaAssistantResponseFormatOptionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<PublicBetaAssistantResponseFormatOptionArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedResponseFormatText>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedResponseFormatJSONObject>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenSharedResponseFormatJSONSchema>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAssistantStreamEventUnion {
    Alternative1(Box<GenBetaAssistantStreamEventThreadCreated>),
    Alternative2(Box<GenBetaAssistantStreamEventThreadRunCreated>),
    Alternative3(Box<GenBetaAssistantStreamEventThreadRunQueued>),
    Alternative4(Box<GenBetaAssistantStreamEventThreadRunInProgress>),
    Alternative5(Box<GenBetaAssistantStreamEventThreadRunRequiresAction>),
    Alternative6(Box<GenBetaAssistantStreamEventThreadRunCompleted>),
    Alternative7(Box<GenBetaAssistantStreamEventThreadRunIncomplete>),
    Alternative8(Box<GenBetaAssistantStreamEventThreadRunFailed>),
    Alternative9(Box<GenBetaAssistantStreamEventThreadRunCancelling>),
    Alternative10(Box<GenBetaAssistantStreamEventThreadRunCancelled>),
    Alternative11(Box<GenBetaAssistantStreamEventThreadRunExpired>),
    Alternative12(Box<GenBetaAssistantStreamEventThreadRunStepCreated>),
    Alternative13(Box<GenBetaAssistantStreamEventThreadRunStepInProgress>),
    Alternative14(Box<GenBetaAssistantStreamEventThreadRunStepDelta>),
    Alternative15(Box<GenBetaAssistantStreamEventThreadRunStepCompleted>),
    Alternative16(Box<GenBetaAssistantStreamEventThreadRunStepFailed>),
    Alternative17(Box<GenBetaAssistantStreamEventThreadRunStepCancelled>),
    Alternative18(Box<GenBetaAssistantStreamEventThreadRunStepExpired>),
    Alternative19(Box<GenBetaAssistantStreamEventThreadMessageCreated>),
    Alternative20(Box<GenBetaAssistantStreamEventThreadMessageInProgress>),
    Alternative21(Box<GenBetaAssistantStreamEventThreadMessageDelta>),
    Alternative22(Box<GenBetaAssistantStreamEventThreadMessageCompleted>),
    Alternative23(Box<GenBetaAssistantStreamEventThreadMessageIncomplete>),
    Alternative24(Box<GenBetaAssistantStreamEventErrorEvent>),
}

impl<'de> Deserialize<'de> for PublicBetaAssistantStreamEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadCreated>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunCreated>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunQueued>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunInProgress>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunRequiresAction>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunCompleted>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunIncomplete>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunFailed>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunCancelling>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunCancelled>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunExpired>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunStepCreated>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunStepInProgress>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunStepDelta>>(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunStepCompleted>>(&value)
        {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunStepFailed>>(&value)
        {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunStepCancelled>>(&value)
        {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadRunStepExpired>>(&value)
        {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadMessageCreated>>(&value)
        {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadMessageInProgress>>(&value)
        {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventThreadMessageDelta>>(&value)
        {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadMessageCompleted>>(&value)
        {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaAssistantStreamEventThreadMessageIncomplete>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantStreamEventErrorEvent>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAssistantToolChoiceOptionUnion {
    Alternative1(PublicBetaAssistantToolChoiceOptionArm0Literal),
    Alternative2(Box<GenBetaAssistantToolChoice>),
}

impl<'de> Deserialize<'de> for PublicBetaAssistantToolChoiceOptionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<PublicBetaAssistantToolChoiceOptionArm0Literal>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAssistantToolChoice>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAssistantToolUnion {
    Alternative1(Box<GenBetaCodeInterpreterTool>),
    Alternative2(Box<GenBetaFileSearchTool>),
    Alternative3(Box<GenBetaFunctionTool>),
}

impl<'de> Deserialize<'de> for PublicBetaAssistantToolUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaCodeInterpreterTool>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaFileSearchTool>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaFunctionTool>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaBetaComputerActionUnion {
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

impl<'de> Deserialize<'de> for PublicBetaBetaComputerActionUnion {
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
pub enum PublicBetaBetaMcpToolCallErrorUnion {
    Alternative1(Box<GenBetaBetaMcpToolCallErrorMcpProtocolError>),
    Alternative2(Box<GenBetaBetaMcpToolCallErrorMcpToolExecutionError>),
    Alternative3(Box<GenBetaBetaMcpToolCallErrorHTTPError>),
}

impl<'de> Deserialize<'de> for PublicBetaBetaMcpToolCallErrorUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaMcpToolCallErrorMcpProtocolError>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaBetaMcpToolCallErrorMcpToolExecutionError>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaBetaMcpToolCallErrorHTTPError>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentBrowserAuthenticationCancelParam {
    pub action: GenBetaAgentBrowserAuthenticationCancelParamActionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentBrowserAuthenticationCancelParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentBrowserAuthenticationSubmitParam {
    pub action: GenBetaAgentBrowserAuthenticationSubmitParamActionLiteral,
    pub fields: Vec<Box<GenBetaAgentBrowserAuthenticationSubmitParamField>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentBrowserAuthenticationSubmitParamTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "selected_option"
    )]
    pub selectedOption: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentBrowserAuthenticationSubmitParamField {
    #[serde(rename = "field_id")]
    pub fieldId: String,
    pub value: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentBrowserOriginAccessParam {
    pub decision: GenBetaAgentBrowserOriginAccessParamDecisionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentBrowserOriginAccessParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentCloseSubagentCallItem {
    pub id: String,
    #[serde(rename = "recipient_agent_id")]
    pub recipientAgentId: String,
    #[serde(rename = "sender_agent_id")]
    pub senderAgentId: String,
    pub status: GenBetaAgentCloseSubagentCallItemStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentCloseSubagentCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentCommandExecutionItem {
    pub id: String,
    pub command: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub cwd: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "duration_ms"
    )]
    pub durationMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "exit_code"
    )]
    pub exitCode: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    pub status: GenBetaAgentCommandExecutionItemStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentCommandExecutionItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentContentEncryptedContentResource {
    #[serde(rename = "encrypted_content")]
    pub encryptedContent: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentContentEncryptedContentResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentCreateSubagentCallItem {
    pub id: String,
    #[serde(rename = "agent_id")]
    pub agentId: String,
    pub content: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort: Optional<String>,
    pub status: GenBetaAgentCreateSubagentCallItemStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentCreateSubagentCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentFunctionCallItem {
    pub id: String,
    pub arguments: Value,
    #[serde(rename = "call_id")]
    pub callId: String,
    pub name: String,
    pub status: GenBetaAgentFunctionCallItemStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentFunctionCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentInterruptSubagentCallItem {
    pub id: String,
    #[serde(rename = "recipient_agent_id")]
    pub recipientAgentId: String,
    #[serde(rename = "sender_agent_id")]
    pub senderAgentId: String,
    pub status: GenBetaAgentInterruptSubagentCallItemStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentInterruptSubagentCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentMcpCallItem {
    pub id: String,
    pub arguments: Value,
    pub error: Value,
    pub name: String,
    pub output: Value,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub status: GenBetaAgentMcpCallItemStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentMcpCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentOutputCommandExecutionOutputDeltaEvent {
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentOutputCommandExecutionOutputDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentOutputItemBrowserAuthenticationRequestItemResource {
    pub id: String,
    pub request: Box<GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequest>,
    #[serde(rename = "request_id")]
    pub requestId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "credential_origin"
    )]
    pub credentialOrigin: Optional<String>,
    pub fields: Vec<Value>,
    pub options: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentOutputItemComputerUseCallItemResource {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenBetaAgentOutputItemComputerUseCallItemResourceOutput>>,
    pub status: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub title: Optional<String>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentOutputItemComputerUseCallItemResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentOutputItemComputerUseCallItemResourceOutput {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentOutputItemComputerUseCallItemResourceOutputTypeLiteral,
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
pub struct GenBetaAgentReasoningItem {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<Value>,
    pub summary: Vec<Value>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentReasoningItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentResumeSubagentCallItem {
    pub id: String,
    #[serde(rename = "recipient_agent_id")]
    pub recipientAgentId: String,
    #[serde(rename = "sender_agent_id")]
    pub senderAgentId: String,
    pub status: Value,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentResumeSubagentCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSendSubagentInputCallItem {
    pub id: String,
    pub content: Vec<Value>,
    #[serde(rename = "recipient_agent_id")]
    pub recipientAgentId: String,
    #[serde(rename = "sender_agent_id")]
    pub senderAgentId: String,
    pub status: Value,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSendSubagentInputCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
    #[serde(rename = "async")]
    pub wireAsync: bool,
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
pub struct GenBetaAgentSessionAssistantMessage {
    pub id: String,
    pub content: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenBetaAgentSessionAssistantMessagePhaseLiteral>,
    pub role: GenBetaAgentSessionAssistantMessageRoleLiteral,
    pub status: Value,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionAssistantMessageTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionBudgetConsumedPercentageEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "spend_control")]
    pub spendControl: Box<GenBetaAgentSessionBudgetConsumedPercentageEventSpendControl>,
    #[serde(rename = "threshold_percentage")]
    pub thresholdPercentage: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionBudgetConsumedPercentageEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionBudgetConsumedPercentageEventSpendControl {
    pub currency: GenBetaAgentSessionBudgetConsumedPercentageEventSpendControlCurrencyLiteral,
    pub limit: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionBudgetReachedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenBetaAgentSession>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionBudgetReachedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenBetaAgentSession>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionCreatedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentConnectedEvent {
    pub environment: Box<GenBetaAgentSessionEnvironmentState>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentConnectedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentDisconnectedEvent {
    pub environment: Box<GenBetaAgentSessionEnvironmentState>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentDisconnectedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentExpiredEvent {
    pub environment: Box<GenBetaAgentSessionEnvironmentState>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentExpiredEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentFailedEvent {
    pub environment: Box<GenBetaAgentSessionEnvironmentState>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentFailedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentPendingEvent {
    pub environment: Box<GenBetaAgentSessionEnvironmentState>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentPendingEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentReadyEvent {
    pub environment: Box<GenBetaAgentSessionEnvironmentState>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentReadyEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentResetEvent {
    #[serde(rename = "environment_id")]
    pub environmentId: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "reset_count")]
    pub resetCount: i64,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentResetEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentState {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenBetaAgentSessionEnvironmentStateError>>,
    pub status: GenBetaAgentSessionEnvironmentStateStatusLiteral,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentStateError {
    pub code: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEnvironmentSuspendedEvent {
    pub environment: Box<GenBetaAgentSessionEnvironmentState>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEnvironmentSuspendedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionErrorEvent {
    pub error: Box<GenBetaSessionError>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionErrorEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEventSessionEventAgentSessionOutcomeCleared {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "outcome_id")]
    pub outcomeId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEventSessionEventAgentSessionOutcomeClearedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompleted {
    pub evaluation: Box<GenBetaAgentsSessionsOutcomeEvaluation>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompletedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailed {
    pub evaluation: Box<GenBetaAgentsSessionsOutcomeEvaluation>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeat {
    pub evaluation: Box<GenBetaAgentsSessionsOutcomeEvaluation>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeatTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterrupted {
    pub evaluation: Box<GenBetaAgentsSessionsOutcomeEvaluation>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterruptedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStarted {
    pub evaluation: Box<GenBetaAgentsSessionsOutcomeEvaluation>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStartedTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSet {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "outcome_id")]
    pub outcomeId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSetTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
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
pub struct GenBetaAgentSessionExpiredEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenBetaAgentSession>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionExpiredEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionFailedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenBetaAgentSession>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionFailedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionIdleEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenBetaAgentSession>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionIdleEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionInProgressEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenBetaAgentSession>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputMessageParam {
    pub content: Vec<Value>,
    pub role: GenBetaAgentSessionInputMessageParamRoleLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing", rename = "type")]
    pub wireType: Omittable<GenBetaAgentSessionInputMessageParamTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancel {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancelTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcome {
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcomeTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResult {
    #[serde(rename = "request_id")]
    pub requestId: String,
    pub response: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResultTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResult {
    #[serde(rename = "request_id")]
    pub requestId: String,
    pub response: Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponse>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponse {
    pub decision: GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseDecisionLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessage {
    pub input: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessageTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcome {
    pub outcome:
        Box<GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeOutcome>,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeOutcome {
    pub input: Value,
    #[serde(rename = "max_iterations")]
    pub maxIterations: i64,
    pub model: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResult {
    #[serde(rename = "call_id")]
    pub callId: String,
    pub success: bool,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResultTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionItemAgentMessageItemResource {
    pub id: String,
    pub content: Vec<Value>,
    #[serde(rename = "recipient_agent_id")]
    pub recipientAgentId: String,
    #[serde(rename = "sender_agent_id")]
    pub senderAgentId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionItemAgentMessageItemResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionItemBrowserAuthenticationRequestItemResource {
    pub id: String,
    pub request: Box<GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequest>,
    #[serde(rename = "request_id")]
    pub requestId: String,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "credential_origin"
    )]
    pub credentialOrigin: Optional<String>,
    pub fields: Vec<Value>,
    pub options: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reason: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResource {
    pub id: String,
    #[serde(rename = "request_id")]
    pub requestId: String,
    pub response: Value,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionItemComputerUseCallItemResource {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Box<GenBetaAgentSessionItemComputerUseCallItemResourceOutput>>,
    pub status: GenBetaAgentSessionItemComputerUseCallItemResourceStatusLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub title: Optional<String>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionItemComputerUseCallItemResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionItemComputerUseCallItemResourceOutput {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionItemComputerUseCallItemResourceOutputTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionItemFunctionCallOutputItemResource {
    pub id: String,
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<GenBetaAgentSessionItemFunctionCallOutputItemResourceOutputUnion>,
    pub status: GenBetaAgentSessionItemFunctionCallOutputItemResourceStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionItemFunctionCallOutputItemResourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionMessage {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    pub content: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenBetaAgentSessionMessagePhaseLiteral>,
    pub role: GenBetaAgentSessionMessageRoleLiteral,
    pub status: GenBetaAgentSessionMessageStatusLiteral,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionMessageTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionMessageContentMessageContentResourceInputImage {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionMessageContentMessageContentResourceInputImageTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionMessageContentMessageContentResourceInputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionMessageContentMessageContentResourceInputTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionMessageContentMessageContentResourceOutputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionMessageContentMessageContentResourceOutputTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenBetaAgentSessionRequiresActionEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenBetaAgentSession>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionRequiresActionEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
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
pub struct GenBetaAgentSessionSubagentActiveEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub subagent: Box<GenBetaSubagent>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionSubagentActiveEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionSubagentClosedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub subagent: Box<GenBetaSubagent>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionSubagentClosedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionSubagentCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub subagent: Box<GenBetaSubagent>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionSubagentCreatedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnCancelledEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub turn: Box<GenBetaAgentsSessionsTurn>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnCancelledEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaTokenUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnCompletedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub turn: Box<GenBetaAgentsSessionsTurn>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnCompletedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaTokenUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnContentPartAddedEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaOutputText>,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnContentPartAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnContentPartDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaOutputText>,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnContentPartDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub turn: Box<GenBetaAgentsSessionsTurn>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnCreatedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnFailedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub turn: Box<GenBetaAgentsSessionsTurn>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnFailedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub usage: Optional<Box<GenBetaTokenUsage>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnInProgressEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub turn: Box<GenBetaAgentsSessionsTurn>,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnInProgressEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnItemAddedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: Value,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_index"
    )]
    pub outputIndex: Optional<i64>,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnItemAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnItemDoneEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: Value,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnItemDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnOutputTextDeltaEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnOutputTextDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnOutputTextDoneEvent {
    #[serde(rename = "content_index")]
    pub contentIndex: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    pub text: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnOutputTextDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnReasoningSummaryPartAddedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaSummaryText>,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnReasoningSummaryPartAddedEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnReasoningSummaryPartDoneEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    pub part: Box<GenBetaSummaryText>,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenBetaAgentSessionTurnReasoningSummaryPartDoneEventStatusLiteral>,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnReasoningSummaryPartDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnReasoningSummaryTextDeltaEvent {
    pub delta: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnReasoningSummaryTextDeltaEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentSessionTurnReasoningSummaryTextDoneEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "output_index")]
    pub outputIndex: i64,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "summary_index")]
    pub summaryIndex: i64,
    pub text: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "turn_id"
    )]
    pub turnId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentSessionTurnReasoningSummaryTextDoneEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub obfuscation: Optional<String>,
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
pub struct GenBetaAgentToolAgentToolResourceAutomations {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceAutomationsTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceComputerUse {
    #[serde(rename = "include_screenshots")]
    pub includeScreenshots: bool,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceComputerUseTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceFunction {
    #[serde(rename = "defer_loading")]
    pub deferLoading: bool,
    pub description: String,
    pub name: String,
    pub parameters: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceFunctionTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceHistory {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "store_id"
    )]
    pub storeId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceHistoryTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceMcp {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools: Optional<Vec<String>>,
    #[serde(rename = "connection_origin")]
    pub connectionOrigin: GenBetaAgentToolAgentToolResourceMcpConnectionOriginLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "credential_id"
    )]
    pub credentialId: Optional<String>,
    #[serde(rename = "request_metadata")]
    pub requestMetadata: BTreeMap<String, Value>,
    pub required: bool,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub transport: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceMcpTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceMemory {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "store_id"
    )]
    pub storeId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceMemoryTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "memory_store_id"
    )]
    pub memoryStoreId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceProgrammaticToolCalling {
    pub enabled: bool,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceWebSearch {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_domains"
    )]
    pub allowedDomains: Optional<Vec<String>>,
    #[serde(rename = "context_size")]
    pub contextSize: GenBetaAgentToolAgentToolResourceWebSearchContextSizeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub location: Optional<Box<GenBetaAgentToolAgentToolResourceWebSearchLocation>>,
    pub mode: GenBetaAgentToolAgentToolResourceWebSearchModeLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolAgentToolResourceWebSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentToolAgentToolResourceWebSearchLocation {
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
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamAutomations {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamAutomationsTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamComputerUse {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamComputerUseTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "include_screenshots"
    )]
    pub includeScreenshots: Omittable<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamFunction {
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "async"
    )]
    pub wireAsync: Omittable<bool>,
    pub description: String,
    pub name: String,
    pub parameters: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamFunctionTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Omittable<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamHistory {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamHistoryTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "store_id"
    )]
    pub storeId: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub transport: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamMcpTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connection_origin"
    )]
    pub connectionOrigin:
        Optional<GenBetaAgentToolParamAgentToolConfigParamMcpConnectionOriginLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "credential_id"
    )]
    pub credentialId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "request_metadata"
    )]
    pub requestMetadata: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub required: Omittable<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamMemory {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamMemoryTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "store_id"
    )]
    pub storeId: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCallingTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub enabled: Omittable<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamToolSearch {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamToolSearchTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamWebSearch {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentToolParamAgentToolConfigParamWebSearchTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_domains"
    )]
    pub allowedDomains: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "context_size"
    )]
    pub contextSize: Optional<GenBetaAgentToolParamAgentToolConfigParamWebSearchContextSizeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub location: Optional<Box<GenBetaAgentToolParamAgentToolConfigParamWebSearchLocation>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<GenBetaAgentToolParamAgentToolConfigParamWebSearchModeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentToolParamAgentToolConfigParamWebSearchLocation {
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
pub struct GenBetaAgentWaitForSubagentsCallItem {
    pub id: String,
    #[serde(rename = "recipient_agent_ids")]
    pub recipientAgentIds: Vec<String>,
    #[serde(rename = "sender_agent_id")]
    pub senderAgentId: String,
    pub status: Value,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentWaitForSubagentsCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentWebSearchCallItem {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub action: Optional<Value>,
    pub status: Value,
    #[serde(rename = "turn_id")]
    pub turnId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentWebSearchCallItemTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenBetaAssistantStreamEventErrorEvent {
    pub data: Box<GenSharedErrorObject>,
    pub event: GenBetaAssistantStreamEventErrorEventEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadCreated {
    pub data: Box<GenBetaThread>,
    pub event: GenBetaAssistantStreamEventThreadCreatedEventLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub enabled: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadMessageCompleted {
    pub data: Box<GenBetaThreadsMessage>,
    pub event: GenBetaAssistantStreamEventThreadMessageCompletedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadMessageCreated {
    pub data: Box<GenBetaThreadsMessage>,
    pub event: GenBetaAssistantStreamEventThreadMessageCreatedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadMessageDelta {
    pub data: Box<GenBetaThreadsMessageDeltaEvent>,
    pub event: GenBetaAssistantStreamEventThreadMessageDeltaEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadMessageInProgress {
    pub data: Box<GenBetaThreadsMessage>,
    pub event: GenBetaAssistantStreamEventThreadMessageInProgressEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadMessageIncomplete {
    pub data: Box<GenBetaThreadsMessage>,
    pub event: GenBetaAssistantStreamEventThreadMessageIncompleteEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunCancelled {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunCancelledEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunCancelling {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunCancellingEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunCompleted {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunCompletedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunCreated {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunCreatedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunExpired {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunExpiredEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunFailed {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunFailedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunInProgress {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunInProgressEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunIncomplete {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunIncompleteEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunQueued {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunQueuedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunRequiresAction {
    pub data: Box<GenBetaThreadsRun>,
    pub event: GenBetaAssistantStreamEventThreadRunRequiresActionEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunStepCancelled {
    pub data: Box<GenBetaThreadsRunsRunStep>,
    pub event: GenBetaAssistantStreamEventThreadRunStepCancelledEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunStepCompleted {
    pub data: Box<GenBetaThreadsRunsRunStep>,
    pub event: GenBetaAssistantStreamEventThreadRunStepCompletedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunStepCreated {
    pub data: Box<GenBetaThreadsRunsRunStep>,
    pub event: GenBetaAssistantStreamEventThreadRunStepCreatedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunStepDelta {
    pub data: Box<GenBetaThreadsRunsRunStepDeltaEvent>,
    pub event: GenBetaAssistantStreamEventThreadRunStepDeltaEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunStepExpired {
    pub data: Box<GenBetaThreadsRunsRunStep>,
    pub event: GenBetaAssistantStreamEventThreadRunStepExpiredEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunStepFailed {
    pub data: Box<GenBetaThreadsRunsRunStep>,
    pub event: GenBetaAssistantStreamEventThreadRunStepFailedEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantStreamEventThreadRunStepInProgress {
    pub data: Box<GenBetaThreadsRunsRunStep>,
    pub event: GenBetaAssistantStreamEventThreadRunStepInProgressEventLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantToolChoice {
    #[serde(rename = "type")]
    pub wireType: GenBetaAssistantToolChoiceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub function: Optional<Box<GenBetaAssistantToolChoiceFunction>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAssistantToolChoiceFunction {
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenBetaBetaContainerAuto {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaContainerAutoTypeLiteral,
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
    pub memoryLimit: Optional<GenBetaBetaContainerAutoMemoryLimitLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "network_policy"
    )]
    pub networkPolicy: Optional<GenBetaBetaContainerAutoNetworkPolicyUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaContainerNetworkPolicyAllowlist {
    #[serde(rename = "allowed_domains")]
    pub allowedDomains: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaContainerNetworkPolicyAllowlistTypeLiteral,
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
pub struct GenBetaBetaContainerNetworkPolicyDisabled {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaContainerNetworkPolicyDisabledTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaContainerNetworkPolicyDomainSecret {
    pub domain: String,
    pub name: String,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaContainerReference {
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaContainerReferenceTypeLiteral,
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
    pub format: Optional<GenBetaBetaCustomToolFormatUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaCustomToolFormatGrammar {
    pub definition: String,
    pub syntax: GenBetaBetaCustomToolFormatGrammarSyntaxLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaCustomToolFormatGrammarTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaCustomToolFormatText {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaCustomToolFormatTextTypeLiteral,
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
    pub content: GenBetaBetaEasyInputMessageContentUnion,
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
    pub filters: Optional<Option<GenBetaBetaFileSearchToolFiltersValueUnion>>,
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
pub struct GenBetaBetaFileSearchToolFiltersComparisonFilter {
    pub key: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFileSearchToolFiltersComparisonFilterTypeLiteral,
    pub value: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaFileSearchToolFiltersCompoundFilter {
    pub filters: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaFileSearchToolFiltersCompoundFilterTypeLiteral,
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
    pub environment: Optional<Option<GenBetaBetaFunctionShellToolEnvironmentValueUnion>>,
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
pub struct GenBetaBetaInlineSkill {
    pub description: String,
    pub name: String,
    pub source: Box<GenBetaBetaInlineSkillSource>,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaInlineSkillTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaInlineSkillSource {
    pub data: String,
    #[serde(rename = "media_type")]
    pub mediaType: GenBetaBetaInlineSkillSourceMediaTypeLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaInlineSkillSourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaLocalEnvironment {
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaLocalEnvironmentTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaLocalSkill {
    pub description: String,
    pub name: String,
    pub path: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaMcpToolCallErrorHTTPError {
    pub code: i64,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaMcpToolCallErrorHTTPErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaMcpToolCallErrorMcpProtocolError {
    pub code: i64,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaMcpToolCallErrorMcpProtocolErrorTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaBetaMcpToolCallErrorMcpToolExecutionError {
    pub content: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaBetaMcpToolCallErrorMcpToolExecutionErrorTypeLiteral,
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
pub struct GenBetaCodeInterpreterTool {
    #[serde(rename = "type")]
    pub wireType: GenBetaCodeInterpreterToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
    pub rankingOptions: Optional<Value>,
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
pub struct GenBetaOutputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaOutputTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaSessionError {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub code: Optional<String>,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaSessionTurnError {
    pub code: GenBetaSessionTurnErrorCodeLiteral,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenBetaSummaryText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaSummaryTextTypeLiteral,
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
pub struct GenBetaThreadToolResources {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "code_interpreter"
    )]
    pub codeInterpreter: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_search"
    )]
    pub fileSearch: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
    pub attachments: Optional<Vec<Value>>,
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
pub struct GenBetaThreadsMessageDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<GenBetaThreadsMessageDeltaRoleLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsMessageDeltaEvent {
    pub id: String,
    pub delta: Box<GenBetaThreadsMessageDelta>,
    pub object: GenBetaThreadsMessageDeltaEventObjectLiteral,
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
    pub status: Value,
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
    pub submitToolOutputs: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunRequiredActionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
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
pub struct GenBetaThreadsRunsRunStepDelta {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "step_details"
    )]
    pub stepDetails: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsRunStepDeltaEvent {
    pub id: String,
    pub delta: Box<GenBetaThreadsRunsRunStepDelta>,
    pub object: GenBetaThreadsRunsRunStepDeltaEventObjectLiteral,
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
    pub steer: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenSharedFunctionDefinition {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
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

pub type PublicBetaAgentContent = PublicBetaAgentContentUnion;
pub type PublicBetaAgentFunctionCallOutput = PublicBetaAgentFunctionCallOutputUnion;
pub type PublicBetaAgentFunctionCallOutputParam = PublicBetaAgentFunctionCallOutputParamUnion;
pub type PublicBetaAgentFunctionCallStatus = PublicBetaAgentFunctionCallStatusLiteral;
pub type PublicBetaAgentOutputItem = PublicBetaAgentOutputItemUnion;
pub type PublicBetaAgentOutputItemStatus = PublicBetaAgentOutputItemStatusLiteral;
pub type PublicBetaAgentSessionEvent = PublicBetaAgentSessionEventUnion;
pub type PublicBetaAgentSessionInputParam = PublicBetaAgentSessionInputParamUnion;
pub type PublicBetaAgentSessionItem = PublicBetaAgentSessionItemUnion;
pub type PublicBetaAgentSessionMessageContent = PublicBetaAgentSessionMessageContentUnion;
pub type PublicBetaAgentTool = PublicBetaAgentToolUnion;
pub type PublicBetaAgentToolParam = PublicBetaAgentToolParamUnion;
pub type PublicBetaAssistantResponseFormatOption = PublicBetaAssistantResponseFormatOptionUnion;
pub type PublicBetaAssistantStreamEvent = PublicBetaAssistantStreamEventUnion;
pub type PublicBetaAssistantTool = PublicBetaAssistantToolUnion;
pub type PublicBetaAssistantToolChoiceOption = PublicBetaAssistantToolChoiceOptionUnion;
pub type PublicBetaBetaComputerAction = PublicBetaBetaComputerActionUnion;
pub type PublicBetaBetaComputerActionList = Vec<Value>;
pub type PublicBetaBetaImageDetail = PublicBetaBetaImageDetailLiteral;
pub type PublicBetaBetaMcpToolCallError = PublicBetaBetaMcpToolCallErrorUnion;
impl std::fmt::Debug for GenBetaAgentBrowserAuthenticationCancelParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserAuthenticationCancelParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserAuthenticationCancelParamActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserAuthenticationCancelParamActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserAuthenticationCancelParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserAuthenticationCancelParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserAuthenticationSubmitParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserAuthenticationSubmitParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserAuthenticationSubmitParamActionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserAuthenticationSubmitParamActionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserAuthenticationSubmitParamField {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserAuthenticationSubmitParamField { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserAuthenticationSubmitParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserAuthenticationSubmitParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserOriginAccessParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserOriginAccessParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserOriginAccessParamDecisionLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserOriginAccessParamDecisionLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentBrowserOriginAccessParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentBrowserOriginAccessParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCloseSubagentCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCloseSubagentCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCloseSubagentCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCloseSubagentCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCloseSubagentCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCloseSubagentCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCommandExecutionItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCommandExecutionItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCommandExecutionItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCommandExecutionItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCommandExecutionItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCommandExecutionItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentContentEncryptedContentResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentContentEncryptedContentResource { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentContentEncryptedContentResourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentContentEncryptedContentResourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCreateSubagentCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCreateSubagentCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCreateSubagentCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCreateSubagentCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentCreateSubagentCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentCreateSubagentCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentFunctionCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentFunctionCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentFunctionCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentFunctionCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentFunctionCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentFunctionCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentInterruptSubagentCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentInterruptSubagentCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentInterruptSubagentCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentInterruptSubagentCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentInterruptSubagentCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentInterruptSubagentCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentMcpCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentMcpCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentMcpCallItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentMcpCallItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentMcpCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentMcpCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputCommandExecutionOutputDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputCommandExecutionOutputDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputCommandExecutionOutputDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputCommandExecutionOutputDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputItemBrowserAuthenticationRequestItemResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputItemBrowserAuthenticationRequestItemResource { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequest { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentOutputItemBrowserAuthenticationRequestItemResourceTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentOutputItemComputerUseCallItemResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputItemComputerUseCallItemResource { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputItemComputerUseCallItemResourceOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputItemComputerUseCallItemResourceOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputItemComputerUseCallItemResourceOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputItemComputerUseCallItemResourceOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentOutputItemComputerUseCallItemResourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentOutputItemComputerUseCallItemResourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoning { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentResumeSubagentCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentResumeSubagentCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentResumeSubagentCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentResumeSubagentCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSendSubagentInputCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSendSubagentInputCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSendSubagentInputCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSendSubagentInputCallItemTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaAgentSessionAgentServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAgentServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAssistantMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAssistantMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAssistantMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAssistantMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAssistantMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAssistantMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionAssistantMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionAssistantMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionBudgetConsumedPercentageEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionBudgetConsumedPercentageEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionBudgetConsumedPercentageEventSpendControl {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionBudgetConsumedPercentageEventSpendControl { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionBudgetConsumedPercentageEventSpendControlCurrencyLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionBudgetConsumedPercentageEventSpendControlCurrencyLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentSessionBudgetConsumedPercentageEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionBudgetConsumedPercentageEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionBudgetReachedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionBudgetReachedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionBudgetReachedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionBudgetReachedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentConnectedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentConnectedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentConnectedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentConnectedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentDisconnectedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentDisconnectedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentDisconnectedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentDisconnectedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentExpiredEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentExpiredEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentExpiredEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentExpiredEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentPendingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentPendingEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentPendingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentPendingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentReadyEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentReadyEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentReadyEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentReadyEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentResetEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentResetEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentResetEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentResetEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentState {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentState { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentStateError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentStateError { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentStateStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentStateStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentSuspendedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentSuspendedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEnvironmentSuspendedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEnvironmentSuspendedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionErrorEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionErrorEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionErrorEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionErrorEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeCleared {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEventSessionEventAgentSessionOutcomeCleared { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeClearedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionEventSessionEventAgentSessionOutcomeClearedTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompleted
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompleted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompletedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationCompletedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailed { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeat
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeat { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeatTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationHeartbeatTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterrupted
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterrupted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterruptedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationInterruptedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStarted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStarted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStartedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEventSessionEventAgentSessionOutcomeEvaluationStartedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSet {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSet { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSetTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionEventSessionEventAgentSessionOutcomeSetTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpiration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpiration { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpirationAnchorLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpirationAnchorLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpiredEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpiredEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionExpiredEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionExpiredEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionIdleEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionIdleEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionIdleEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionIdleEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputMessageParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputMessageParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputMessageParamRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputMessageParamRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputMessageParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputMessageParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancel { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancelTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputCancelTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcome
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcome { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcomeTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputClearOutcomeTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResult { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResult { .. }")} }
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResultTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputComputerUseApprovalRequestResultTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResult
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResult { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponse { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponse { .. }")} }
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseDecisionLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseDecisionLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultResponseTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMcpApprovalRequestResultTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessage { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessageTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcome {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcome { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeOutcome
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeOutcome { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputSetOutcomeTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResult { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResultTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionInputParamSessionInputParamAgentSessionInputToolResultTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemAgentMessageItemResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemAgentMessageItemResource { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemAgentMessageItemResourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemAgentMessageItemResourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemBrowserAuthenticationRequestItemResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemBrowserAuthenticationRequestItemResource { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequest { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionItemBrowserAuthenticationRequestItemResourceTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResource { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResourceTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionItemComputerUseApprovalRequestResultItemResourceTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemComputerUseCallItemResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemComputerUseCallItemResource { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemComputerUseCallItemResourceOutput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemComputerUseCallItemResourceOutput { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemComputerUseCallItemResourceOutputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemComputerUseCallItemResourceOutputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemComputerUseCallItemResourceStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemComputerUseCallItemResourceStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemComputerUseCallItemResourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemComputerUseCallItemResourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemFunctionCallOutputItemResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemFunctionCallOutputItemResource { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemFunctionCallOutputItemResourceOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemFunctionCallOutputItemResourceOutputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemFunctionCallOutputItemResourceStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemFunctionCallOutputItemResourceStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionItemFunctionCallOutputItemResourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionItemFunctionCallOutputItemResourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessageContentMessageContentResourceInputImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessageContentMessageContentResourceInputImage { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionMessageContentMessageContentResourceInputImageTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionMessageContentMessageContentResourceInputImageTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessageContentMessageContentResourceInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessageContentMessageContentResourceInputText { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionMessageContentMessageContentResourceInputTextTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionMessageContentMessageContentResourceInputTextTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessageContentMessageContentResourceOutputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessageContentMessageContentResourceOutputText { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentSessionMessageContentMessageContentResourceOutputTextTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentSessionMessageContentMessageContentResourceOutputTextTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessageStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessageStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionOutcome {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionOutcome { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionOutcomeInputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionOutcomeInputUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionPromptCacheOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionPromptCacheOptionsTtlLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionPromptCacheOptionsTtlLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionRequiresActionEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionRequiresActionEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionRequiresActionEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionRequiresActionEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionReviewLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionReviewLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSpendControl {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSpendControl { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSubagentActiveEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSubagentActiveEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSubagentActiveEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSubagentActiveEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSubagentClosedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSubagentClosedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSubagentClosedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSubagentClosedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSubagentCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSubagentCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionSubagentCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionSubagentCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnCancelledEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnCancelledEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnCancelledEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnCancelledEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnCompletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnCompletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnCompletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnCompletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnContentPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnContentPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnContentPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnContentPartAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnContentPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnContentPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnContentPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnContentPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnFailedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnFailedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnFailedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnFailedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnInProgressEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnInProgressEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnInProgressEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnInProgressEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnItemAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnItemAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnItemAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnItemAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnItemDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnItemDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnItemDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnItemDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnOutputTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnOutputTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnOutputTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnOutputTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnOutputTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnOutputTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnOutputTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnOutputTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryPartAddedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryPartAddedEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryPartAddedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryPartAddedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryPartDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryPartDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryPartDoneEventStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryPartDoneEventStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryPartDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryPartDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryTextDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryTextDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryTextDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryTextDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryTextDoneEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryTextDoneEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentSessionTurnReasoningSummaryTextDoneEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentSessionTurnReasoningSummaryTextDoneEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentText { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentTextVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentTextVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceAutomations {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceAutomations { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceAutomationsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceAutomationsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceComputerUse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceComputerUse { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceComputerUseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceComputerUseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceFunctionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceHistory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceHistory { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceHistoryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceHistoryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceMcp { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceMcpConnectionOriginLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceMcpConnectionOriginLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceMemory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceMemory { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceMemoryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceMemoryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceProgrammaticToolCallingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceProgrammaticToolCallingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceWebSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceWebSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceWebSearchLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceWebSearchLocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceWebSearchModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceWebSearchModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolAgentToolResourceWebSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolAgentToolResourceWebSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamAutomations {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamAutomations { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamAutomationsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamAutomationsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamComputerUse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamComputerUse { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamComputerUseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamComputerUseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamFunctionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamHistory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamHistory { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamHistoryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamHistoryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamMcp { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamMcpConnectionOriginLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamMcpConnectionOriginLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamMemory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamMemory { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamMemoryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamMemoryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCallingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentToolParamAgentToolConfigParamProgrammaticToolCallingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamToolSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamToolSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamToolSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamToolSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamWebSearchContextSizeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamWebSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamWebSearchLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamWebSearchLocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamWebSearchModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamWebSearchModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentToolParamAgentToolConfigParamWebSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentToolParamAgentToolConfigParamWebSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentWaitForSubagentsCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentWaitForSubagentsCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentWaitForSubagentsCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentWaitForSubagentsCallItemTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentWebSearchCallItem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentWebSearchCallItem { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentWebSearchCallItemTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentWebSearchCallItemTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaAgentsSessionsTurn {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurn { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsSessionsTurnPromptCacheOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsSessionsTurnPromptCacheOptions { .. }")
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
impl std::fmt::Debug for GenBetaAssistantStreamEventErrorEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventErrorEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventErrorEventEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventErrorEventEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadCreated { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadCreatedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadCreatedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageCompleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageCompletedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageCompletedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageCreated { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageCreatedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageCreatedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageDeltaEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageDeltaEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageInProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageInProgress { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageInProgressEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageInProgressEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageIncomplete {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageIncomplete { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadMessageIncompleteEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadMessageIncompleteEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCancelled {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCancelled { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCancelledEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCancelledEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCancelling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCancelling { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCancellingEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCancellingEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCompleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCompletedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCompletedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCreated { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunCreatedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunCreatedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunExpired {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunExpired { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunExpiredEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunExpiredEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunFailed { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunFailedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunFailedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunInProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunInProgress { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunInProgressEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunInProgressEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunIncomplete {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunIncomplete { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunIncompleteEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunIncompleteEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunQueued {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunQueued { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunQueuedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunQueuedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunRequiresAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunRequiresAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunRequiresActionEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunRequiresActionEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepCancelled {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepCancelled { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepCancelledEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepCancelledEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepCompleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepCompleted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepCompletedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepCompletedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepCreated { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepCreatedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepCreatedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepDeltaEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepDeltaEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepExpired {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepExpired { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepExpiredEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepExpiredEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepFailed { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepFailedEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepFailedEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepInProgress {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepInProgress { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantStreamEventThreadRunStepInProgressEventLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantStreamEventThreadRunStepInProgressEventLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantToolChoice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantToolChoice { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantToolChoiceFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantToolChoiceFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAssistantToolChoiceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAssistantToolChoiceTypeLiteral { .. }")
    }
}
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
impl std::fmt::Debug for GenBetaBetaContainerAuto {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerAuto { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerAutoMemoryLimitLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerAutoMemoryLimitLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerAutoNetworkPolicyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerAutoNetworkPolicyUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerAutoTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerAutoTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerNetworkPolicyAllowlist {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerNetworkPolicyAllowlist { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerNetworkPolicyAllowlistTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerNetworkPolicyAllowlistTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerNetworkPolicyDisabled {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerNetworkPolicyDisabled { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerNetworkPolicyDisabledTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerNetworkPolicyDisabledTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerNetworkPolicyDomainSecret {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerNetworkPolicyDomainSecret { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaContainerReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaContainerReferenceTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaCustomToolFormatGrammar {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolFormatGrammar { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolFormatGrammarSyntaxLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolFormatGrammarSyntaxLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolFormatGrammarTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolFormatGrammarTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolFormatText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolFormatText { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolFormatTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolFormatTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaCustomToolFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaCustomToolFormatUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaEasyInputMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaEasyInputMessageContentUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaFileSearchToolFiltersComparisonFilter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolFiltersComparisonFilter { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolFiltersComparisonFilterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolFiltersComparisonFilterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolFiltersCompoundFilter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolFiltersCompoundFilter { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolFiltersCompoundFilterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolFiltersCompoundFilterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaFileSearchToolFiltersValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFileSearchToolFiltersValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaFunctionShellToolEnvironmentValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaFunctionShellToolEnvironmentValueUnion { .. }")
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
impl std::fmt::Debug for GenBetaBetaInlineSkill {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaInlineSkill { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaInlineSkillSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaInlineSkillSource { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaInlineSkillSourceMediaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaInlineSkillSourceMediaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaInlineSkillSourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaInlineSkillSourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaInlineSkillTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaInlineSkillTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaLocalEnvironment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaLocalEnvironment { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaLocalEnvironmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaLocalEnvironmentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaLocalSkill {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaLocalSkill { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolCallErrorHTTPError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolCallErrorHTTPError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolCallErrorHTTPErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolCallErrorHTTPErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolCallErrorMcpProtocolError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolCallErrorMcpProtocolError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolCallErrorMcpProtocolErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolCallErrorMcpProtocolErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolCallErrorMcpToolExecutionError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolCallErrorMcpToolExecutionError { .. }")
    }
}
impl std::fmt::Debug for GenBetaBetaMcpToolCallErrorMcpToolExecutionErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaMcpToolCallErrorMcpToolExecutionErrorTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaBetaNamespaceToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaBetaNamespaceToolTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaMultiAgentConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMultiAgentConfig { .. }")
    }
}
impl std::fmt::Debug for GenBetaOutputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaOutputText { .. }")
    }
}
impl std::fmt::Debug for GenBetaOutputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaOutputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaSessionError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSessionError { .. }")
    }
}
impl std::fmt::Debug for GenBetaSessionTurnError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSessionTurnError { .. }")
    }
}
impl std::fmt::Debug for GenBetaSessionTurnErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSessionTurnErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaSubagent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSubagent { .. }")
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
impl std::fmt::Debug for GenBetaSummaryText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSummaryText { .. }")
    }
}
impl std::fmt::Debug for GenBetaSummaryTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSummaryTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThread {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThread { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadToolResources {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadToolResources { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessage { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageDeltaEventObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageDeltaEventObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageDeltaRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageDeltaRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsMessageIncompleteDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsMessageIncompleteDetails { .. }")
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
impl std::fmt::Debug for GenBetaThreadsRun {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRun { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunIncompleteDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunIncompleteDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunIncompleteDetailsReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunIncompleteDetailsReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunLastError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunLastError { .. }")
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
impl std::fmt::Debug for GenBetaThreadsRunRequiredAction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunRequiredAction { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunRequiredActionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunRequiredActionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunTruncationStrategy {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunTruncationStrategy { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunTruncationStrategyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunTruncationStrategyTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaThreadsRunsRunStepDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepDeltaEventObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepDeltaEventObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepLastError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepLastError { .. }")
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
impl std::fmt::Debug for GenSharedFunctionDefinition {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedFunctionDefinition { .. }")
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
impl std::fmt::Debug for GenSharedResponseFormatTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenSharedResponseFormatTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentFunctionCallOutputParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentFunctionCallOutputParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentFunctionCallOutputUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentFunctionCallOutputUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentFunctionCallStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentFunctionCallStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentOutputItemStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentOutputItemStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentOutputItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentOutputItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentSessionEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentSessionEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentSessionInputParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentSessionInputParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentSessionItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentSessionItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentSessionMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentSessionMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentToolParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentToolParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentToolUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentToolUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAssistantResponseFormatOptionArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAssistantResponseFormatOptionArm0Literal { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAssistantResponseFormatOptionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAssistantResponseFormatOptionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAssistantStreamEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAssistantStreamEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAssistantToolChoiceOptionArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAssistantToolChoiceOptionArm0Literal { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAssistantToolChoiceOptionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAssistantToolChoiceOptionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAssistantToolUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAssistantToolUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaComputerActionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaComputerActionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaImageDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaImageDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaBetaMcpToolCallErrorUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaBetaMcpToolCallErrorUnion { .. }")
    }
}
