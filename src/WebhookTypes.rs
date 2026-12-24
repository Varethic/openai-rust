// Generated source-qualified webhook event models; see docs/WebhookModelContracts.json.
use crate::Models::Optional;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentExpiredWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentExpiredWebhookEventTypeLiteral {
    #[serde(rename = "agent.environment.expired")]
    AgentEnvironmentExpired,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentFailedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentFailedWebhookEventTypeLiteral {
    #[serde(rename = "agent.environment.failed")]
    AgentEnvironmentFailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentReadyWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentReadyWebhookEventTypeLiteral {
    #[serde(rename = "agent.environment.ready")]
    AgentEnvironmentReady,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentSuspendedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentEnvironmentSuspendedWebhookEventTypeLiteral {
    #[serde(rename = "agent.environment.suspended")]
    AgentEnvironmentSuspended,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionActionRequiredWebhookEventDataRequiredActionTypeLiteral {
    #[serde(rename = "computer_use_approval_request")]
    ComputerUseApprovalRequest,
    #[serde(rename = "mcp_approval_request")]
    McpApprovalRequest,
    #[serde(rename = "function_call")]
    FunctionCall,
    #[serde(rename = "environment_connection")]
    EnvironmentConnection,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionActionRequiredWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionActionRequiredWebhookEventTypeLiteral {
    #[serde(rename = "agent.session.action_required")]
    AgentSessionActionRequired,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionCreatedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionCreatedWebhookEventTypeLiteral {
    #[serde(rename = "agent.session.created")]
    AgentSessionCreated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionFailedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionFailedWebhookEventTypeLiteral {
    #[serde(rename = "agent.session.failed")]
    AgentSessionFailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionIdleWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionIdleWebhookEventTypeLiteral {
    #[serde(rename = "agent.session.idle")]
    AgentSessionIdle,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionInProgressWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksAgentSessionInProgressWebhookEventTypeLiteral {
    #[serde(rename = "agent.session.in_progress")]
    AgentSessionInProgress,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchCancelledWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchCancelledWebhookEventTypeLiteral {
    #[serde(rename = "batch.cancelled")]
    BatchCancelled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchCompletedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchCompletedWebhookEventTypeLiteral {
    #[serde(rename = "batch.completed")]
    BatchCompleted,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchExpiredWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchExpiredWebhookEventTypeLiteral {
    #[serde(rename = "batch.expired")]
    BatchExpired,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchFailedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksBatchFailedWebhookEventTypeLiteral {
    #[serde(rename = "batch.failed")]
    BatchFailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksEvalRunCanceledWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksEvalRunCanceledWebhookEventTypeLiteral {
    #[serde(rename = "eval.run.canceled")]
    EvalRunCanceled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksEvalRunFailedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksEvalRunFailedWebhookEventTypeLiteral {
    #[serde(rename = "eval.run.failed")]
    EvalRunFailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksEvalRunSucceededWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksEvalRunSucceededWebhookEventTypeLiteral {
    #[serde(rename = "eval.run.succeeded")]
    EvalRunSucceeded,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksFineTuningJobCancelledWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksFineTuningJobCancelledWebhookEventTypeLiteral {
    #[serde(rename = "fine_tuning.job.cancelled")]
    FineTuningJobCancelled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksFineTuningJobFailedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksFineTuningJobFailedWebhookEventTypeLiteral {
    #[serde(rename = "fine_tuning.job.failed")]
    FineTuningJobFailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksFineTuningJobSucceededWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksFineTuningJobSucceededWebhookEventTypeLiteral {
    #[serde(rename = "fine_tuning.job.succeeded")]
    FineTuningJobSucceeded,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksHealthAlertResolvedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksHealthAlertResolvedWebhookEventTypeLiteral {
    #[serde(rename = "health.alert.resolved")]
    HealthAlertResolved,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksHealthAlertTriggeredWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksHealthAlertTriggeredWebhookEventTypeLiteral {
    #[serde(rename = "health.alert.triggered")]
    HealthAlertTriggered,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveCallIncomingWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveCallIncomingWebhookEventTypeLiteral {
    #[serde(rename = "live.call.incoming")]
    LiveCallIncoming,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveTransportConnectedWebhookEventDataTypeLiteral {
    #[serde(rename = "webrtc")]
    Webrtc,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveTransportConnectedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveTransportConnectedWebhookEventTypeLiteral {
    #[serde(rename = "live.transport.connected")]
    LiveTransportConnected,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveTransportIncomingWebhookEventDataTypeLiteral {
    #[serde(rename = "sip")]
    Sip,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveTransportIncomingWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksLiveTransportIncomingWebhookEventTypeLiteral {
    #[serde(rename = "live.transport.incoming")]
    LiveTransportIncoming,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksRealtimeCallIncomingWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksRealtimeCallIncomingWebhookEventTypeLiteral {
    #[serde(rename = "realtime.call.incoming")]
    RealtimeCallIncoming,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseCancelledWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseCancelledWebhookEventTypeLiteral {
    #[serde(rename = "response.cancelled")]
    ResponseCancelled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseCompletedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseCompletedWebhookEventTypeLiteral {
    #[serde(rename = "response.completed")]
    ResponseCompleted,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseFailedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseFailedWebhookEventTypeLiteral {
    #[serde(rename = "response.failed")]
    ResponseFailed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseIncompleteWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksResponseIncompleteWebhookEventTypeLiteral {
    #[serde(rename = "response.incomplete")]
    ResponseIncomplete,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyAlertCreatedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyAlertCreatedWebhookEventTypeLiteral {
    #[serde(rename = "safety.alert.created")]
    SafetyAlertCreated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyDeactivationIssuedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyDeactivationIssuedWebhookEventTypeLiteral {
    #[serde(rename = "safety.deactivation_issued")]
    SafetyDeactivationIssued,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyOrgAlertCreatedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyOrgAlertCreatedWebhookEventTypeLiteral {
    #[serde(rename = "safety.org_alert.created")]
    SafetyOrgAlertCreated,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyWarningIssuedWebhookEventObjectLiteral {
    #[serde(rename = "event")]
    Event,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksSafetyWarningIssuedWebhookEventTypeLiteral {
    #[serde(rename = "safety.warning_issued")]
    SafetyWarningIssued,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentExpiredWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentEnvironmentExpiredWebhookEventData>,
    pub object: GenWebhooksAgentEnvironmentExpiredWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentEnvironmentExpiredWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentExpiredWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentFailedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentEnvironmentFailedWebhookEventData>,
    pub object: GenWebhooksAgentEnvironmentFailedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentEnvironmentFailedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentFailedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentReadyWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentEnvironmentReadyWebhookEventData>,
    pub object: GenWebhooksAgentEnvironmentReadyWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentEnvironmentReadyWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentReadyWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentSuspendedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentEnvironmentSuspendedWebhookEventData>,
    pub object: GenWebhooksAgentEnvironmentSuspendedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentEnvironmentSuspendedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentEnvironmentSuspendedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionActionRequiredWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentSessionActionRequiredWebhookEventData>,
    pub object: GenWebhooksAgentSessionActionRequiredWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentSessionActionRequiredWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionActionRequiredWebhookEventData {
    pub id: String,
    #[serde(rename = "required_action")]
    pub requiredAction: Box<GenWebhooksAgentSessionActionRequiredWebhookEventDataRequiredAction>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionActionRequiredWebhookEventDataRequiredAction {
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentSessionActionRequiredWebhookEventDataRequiredActionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionCreatedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentSessionCreatedWebhookEventData>,
    pub object: GenWebhooksAgentSessionCreatedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentSessionCreatedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionCreatedWebhookEventData {
    pub id: String,
    #[serde(rename = "environment_type")]
    pub environmentType: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub connect: Optional<Box<GenWebhooksAgentSessionCreatedWebhookEventDataConnect>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "environment_id"
    )]
    pub environmentId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionCreatedWebhookEventDataConnect {
    #[serde(rename = "remote_url")]
    pub remoteUrl: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionFailedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentSessionFailedWebhookEventData>,
    pub object: GenWebhooksAgentSessionFailedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentSessionFailedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionFailedWebhookEventData {
    pub id: String,
    #[serde(rename = "environment_type")]
    pub environmentType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "environment_id"
    )]
    pub environmentId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionIdleWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentSessionIdleWebhookEventData>,
    pub object: GenWebhooksAgentSessionIdleWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentSessionIdleWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionIdleWebhookEventData {
    pub id: String,
    #[serde(rename = "environment_type")]
    pub environmentType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "environment_id"
    )]
    pub environmentId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionInProgressWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksAgentSessionInProgressWebhookEventData>,
    pub object: GenWebhooksAgentSessionInProgressWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksAgentSessionInProgressWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksAgentSessionInProgressWebhookEventData {
    pub id: String,
    #[serde(rename = "environment_type")]
    pub environmentType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "environment_id"
    )]
    pub environmentId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchCancelledWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksBatchCancelledWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksBatchCancelledWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksBatchCancelledWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchCancelledWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchCompletedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksBatchCompletedWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksBatchCompletedWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksBatchCompletedWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchCompletedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchExpiredWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksBatchExpiredWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksBatchExpiredWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksBatchExpiredWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchExpiredWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchFailedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksBatchFailedWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksBatchFailedWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksBatchFailedWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksBatchFailedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksEvalRunCanceledWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksEvalRunCanceledWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksEvalRunCanceledWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksEvalRunCanceledWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksEvalRunCanceledWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksEvalRunFailedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksEvalRunFailedWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksEvalRunFailedWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksEvalRunFailedWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksEvalRunFailedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksEvalRunSucceededWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksEvalRunSucceededWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksEvalRunSucceededWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksEvalRunSucceededWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksEvalRunSucceededWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksFineTuningJobCancelledWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksFineTuningJobCancelledWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksFineTuningJobCancelledWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksFineTuningJobCancelledWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksFineTuningJobCancelledWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksFineTuningJobFailedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksFineTuningJobFailedWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksFineTuningJobFailedWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksFineTuningJobFailedWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksFineTuningJobFailedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksFineTuningJobSucceededWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksFineTuningJobSucceededWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksFineTuningJobSucceededWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksFineTuningJobSucceededWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksFineTuningJobSucceededWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksHealthAlertResolvedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksHealthAlertResolvedWebhookEventData>,
    pub object: GenWebhooksHealthAlertResolvedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksHealthAlertResolvedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksHealthAlertResolvedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksHealthAlertTriggeredWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksHealthAlertTriggeredWebhookEventData>,
    pub object: GenWebhooksHealthAlertTriggeredWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksHealthAlertTriggeredWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksHealthAlertTriggeredWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveCallIncomingWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksLiveCallIncomingWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksLiveCallIncomingWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksLiveCallIncomingWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveCallIncomingWebhookEventData {
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "sip_headers")]
    pub sipHeaders: Vec<Box<GenWebhooksLiveCallIncomingWebhookEventDataSipHeader>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sip_media_security"
    )]
    pub sipMediaSecurity: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveCallIncomingWebhookEventDataSipHeader {
    pub name: String,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveTransportConnectedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksLiveTransportConnectedWebhookEventData>,
    pub object: GenWebhooksLiveTransportConnectedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksLiveTransportConnectedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveTransportConnectedWebhookEventData {
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksLiveTransportConnectedWebhookEventDataTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveTransportIncomingWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksLiveTransportIncomingWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksLiveTransportIncomingWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksLiveTransportIncomingWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveTransportIncomingWebhookEventData {
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "sip_headers")]
    pub sipHeaders: Vec<Box<GenWebhooksLiveTransportIncomingWebhookEventDataSipHeader>>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksLiveTransportIncomingWebhookEventDataTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sip_media_security"
    )]
    pub sipMediaSecurity: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksLiveTransportIncomingWebhookEventDataSipHeader {
    pub name: String,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksRealtimeCallIncomingWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksRealtimeCallIncomingWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksRealtimeCallIncomingWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksRealtimeCallIncomingWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksRealtimeCallIncomingWebhookEventData {
    #[serde(rename = "call_id")]
    pub callId: String,
    #[serde(rename = "sip_headers")]
    pub sipHeaders: Vec<Box<GenWebhooksRealtimeCallIncomingWebhookEventDataSipHeader>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sip_media_security"
    )]
    pub sipMediaSecurity: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksRealtimeCallIncomingWebhookEventDataSipHeader {
    pub name: String,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseCancelledWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksResponseCancelledWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksResponseCancelledWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksResponseCancelledWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseCancelledWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseCompletedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksResponseCompletedWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksResponseCompletedWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksResponseCompletedWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseCompletedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseFailedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksResponseFailedWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksResponseFailedWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksResponseFailedWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseFailedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseIncompleteWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksResponseIncompleteWebhookEventData>,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksResponseIncompleteWebhookEventTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<GenWebhooksResponseIncompleteWebhookEventObjectLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksResponseIncompleteWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyAlertCreatedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksSafetyAlertCreatedWebhookEventData>,
    pub object: GenWebhooksSafetyAlertCreatedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksSafetyAlertCreatedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyAlertCreatedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyDeactivationIssuedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksSafetyDeactivationIssuedWebhookEventData>,
    pub object: GenWebhooksSafetyDeactivationIssuedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksSafetyDeactivationIssuedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyDeactivationIssuedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyOrgAlertCreatedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksSafetyOrgAlertCreatedWebhookEventData>,
    pub object: GenWebhooksSafetyOrgAlertCreatedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksSafetyOrgAlertCreatedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyOrgAlertCreatedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyWarningIssuedWebhookEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub data: Box<GenWebhooksSafetyWarningIssuedWebhookEventData>,
    pub object: GenWebhooksSafetyWarningIssuedWebhookEventObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenWebhooksSafetyWarningIssuedWebhookEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksSafetyWarningIssuedWebhookEventData {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum UnwrapWebhookEvent {
    AgentEnvironmentExpired(Box<GenWebhooksAgentEnvironmentExpiredWebhookEvent>),
    AgentEnvironmentFailed(Box<GenWebhooksAgentEnvironmentFailedWebhookEvent>),
    AgentEnvironmentReady(Box<GenWebhooksAgentEnvironmentReadyWebhookEvent>),
    AgentEnvironmentSuspended(Box<GenWebhooksAgentEnvironmentSuspendedWebhookEvent>),
    AgentSessionActionRequired(Box<GenWebhooksAgentSessionActionRequiredWebhookEvent>),
    AgentSessionCreated(Box<GenWebhooksAgentSessionCreatedWebhookEvent>),
    AgentSessionFailed(Box<GenWebhooksAgentSessionFailedWebhookEvent>),
    AgentSessionIdle(Box<GenWebhooksAgentSessionIdleWebhookEvent>),
    AgentSessionInProgress(Box<GenWebhooksAgentSessionInProgressWebhookEvent>),
    BatchCancelled(Box<GenWebhooksBatchCancelledWebhookEvent>),
    BatchCompleted(Box<GenWebhooksBatchCompletedWebhookEvent>),
    BatchExpired(Box<GenWebhooksBatchExpiredWebhookEvent>),
    BatchFailed(Box<GenWebhooksBatchFailedWebhookEvent>),
    EvalRunCanceled(Box<GenWebhooksEvalRunCanceledWebhookEvent>),
    EvalRunFailed(Box<GenWebhooksEvalRunFailedWebhookEvent>),
    EvalRunSucceeded(Box<GenWebhooksEvalRunSucceededWebhookEvent>),
    FineTuningJobCancelled(Box<GenWebhooksFineTuningJobCancelledWebhookEvent>),
    FineTuningJobFailed(Box<GenWebhooksFineTuningJobFailedWebhookEvent>),
    FineTuningJobSucceeded(Box<GenWebhooksFineTuningJobSucceededWebhookEvent>),
    LiveCallIncoming(Box<GenWebhooksLiveCallIncomingWebhookEvent>),
    LiveTransportConnected(Box<GenWebhooksLiveTransportConnectedWebhookEvent>),
    LiveTransportIncoming(Box<GenWebhooksLiveTransportIncomingWebhookEvent>),
    RealtimeCallIncoming(Box<GenWebhooksRealtimeCallIncomingWebhookEvent>),
    ResponseCancelled(Box<GenWebhooksResponseCancelledWebhookEvent>),
    ResponseCompleted(Box<GenWebhooksResponseCompletedWebhookEvent>),
    ResponseFailed(Box<GenWebhooksResponseFailedWebhookEvent>),
    ResponseIncomplete(Box<GenWebhooksResponseIncompleteWebhookEvent>),
    SafetyAlertCreated(Box<GenWebhooksSafetyAlertCreatedWebhookEvent>),
    SafetyDeactivationIssued(Box<GenWebhooksSafetyDeactivationIssuedWebhookEvent>),
    SafetyOrgAlertCreated(Box<GenWebhooksSafetyOrgAlertCreatedWebhookEvent>),
    SafetyWarningIssued(Box<GenWebhooksSafetyWarningIssuedWebhookEvent>),
    HealthAlertResolved(Box<GenWebhooksHealthAlertResolvedWebhookEvent>),
    HealthAlertTriggered(Box<GenWebhooksHealthAlertTriggeredWebhookEvent>),
}
