// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use crate::Omittable;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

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
pub enum GenBetaAgentReasoningSummaryLiteral {
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
    #[serde(rename = "auto")]
    Auto,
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
pub enum GenBetaAgentsAutomationAgentConfigServiceTierLiteral {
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
pub enum GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgentTypeLiteral {
    #[serde(rename = "agent")]
    Agent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloperTypeLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNoneTypeLiteral {
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedContainerSizeLiteral
{
    #[serde(rename = "small")]
    Small,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "large")]
    Large,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetworkAccessLiteral
{
    #[serde(rename = "enabled")]
    Enabled,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "restricted")]
    Restricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedTypeLiteral {
    #[serde(rename = "openai_hosted")]
    OpenaiHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHostedTypeLiteral {
    #[serde(rename = "self_hosted")]
    SelfHosted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSessionTypeLiteral {
    #[serde(rename = "existing_session")]
    ExistingSession,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationTargetAutomationTargetResourceNewSessionTypeLiteral {
    #[serde(rename = "new_session")]
    NewSession,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSessionTypeLiteral {
    #[serde(rename = "existing_session")]
    ExistingSession,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgentServiceTierLiteral {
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
pub enum GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionTypeLiteral {
    #[serde(rename = "new_session")]
    NewSession,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomationTypeLiteral
{
    #[serde(rename = "automation")]
    Automation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManualTypeLiteral
{
    #[serde(rename = "manual")]
    Manual,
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
pub enum GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariableTypeLiteral
{
    #[serde(rename = "environment_variable")]
    EnvironmentVariable,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthTypeLiteral
{
    #[serde(rename = "mcp_oauth")]
    McpOauth,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearerTypeLiteral
{
    #[serde(rename = "static_bearer")]
    StaticBearer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariableTypeLiteral
{
    #[serde(rename = "environment_variable")]
    EnvironmentVariable,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthTypeLiteral
{
    #[serde(rename = "mcp_oauth")]
    McpOauth,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearerTypeLiteral
{
    #[serde(rename = "static_bearer")]
    StaticBearer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariableTypeLiteral
{
    #[serde(rename = "environment_variable")]
    EnvironmentVariable,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthTypeLiteral {
    #[serde(rename = "mcp_oauth")]
    McpOauth,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearerTypeLiteral {
    #[serde(rename = "static_bearer")]
    StaticBearer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimitedTypeLiteral
{
    #[serde(rename = "limited")]
    Limited,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestrictedTypeLiteral
{
    #[serde(rename = "unrestricted")]
    Unrestricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimitedTypeLiteral
{
    #[serde(rename = "limited")]
    Limited,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestrictedTypeLiteral
{
    #[serde(rename = "unrestricted")]
    Unrestricted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral
{
    #[serde(rename = "client_secret_basic")]
    ClientSecretBasic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral
{
    #[serde(rename = "client_secret_post")]
    ClientSecretPost,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNoneTypeLiteral
{
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasicTypeLiteral
{
    #[serde(rename = "client_secret_basic")]
    ClientSecretBasic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPostTypeLiteral
{
    #[serde(rename = "client_secret_post")]
    ClientSecretPost,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNoneTypeLiteral
{
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral
{
    #[serde(rename = "client_secret_basic")]
    ClientSecretBasic,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral
{
    #[serde(rename = "client_secret_post")]
    ClientSecretPost,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitAttachmentTypeLiteral {
    #[serde(rename = "image")]
    Image,
    #[serde(rename = "file")]
    File,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitResponseOutputTextTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaChatkitChatKitThreadItemListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInlineTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedEnvironmentFileIDTypeLiteral {
    #[serde(rename = "file_id")]
    FileId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileIDTypeLiteral {
    #[serde(rename = "file_id")]
    FileId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInlineTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedSkillHostedSkillResourceInlineTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedSkillParamHostedSkillParamInlineTypeLiteral {
    #[serde(rename = "inline")]
    Inline,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedSkillParamHostedSkillParamSkillReferenceTypeLiteral {
    #[serde(rename = "skill_reference")]
    SkillReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaHostedSkillReferenceTypeLiteral {
    #[serde(rename = "skill_reference")]
    SkillReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaInlineCapabilitySourceParamMediaTypeLiteral {
    #[serde(rename = "application/zip")]
    ApplicationZip,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaInlineCapabilitySourceParamTypeLiteral {
    #[serde(rename = "base64")]
    Base64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaInputContentInputContentResourceInputImageTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaInputContentInputContentResourceInputTextTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaInputContentParamInputContentParamInputImageTypeLiteral {
    #[serde(rename = "input_image")]
    InputImage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaInputContentParamInputContentParamInputTextTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaMcpTransportMcpTransportResourceHTTPTypeLiteral {
    #[serde(rename = "http")]
    Http,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaMcpTransportMcpTransportResourceStdioTypeLiteral {
    #[serde(rename = "stdio")]
    Stdio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaMcpTransportParamMcpTransportConfigParamHTTPTypeLiteral {
    #[serde(rename = "http")]
    Http,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaMcpTransportParamMcpTransportConfigParamStdioTypeLiteral {
    #[serde(rename = "stdio")]
    Stdio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaOutputTextTypeLiteral {
    #[serde(rename = "output_text")]
    OutputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomationsTypeLiteral {
    #[serde(rename = "automations")]
    Automations,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUseTypeLiteral {
    #[serde(rename = "computer_use")]
    ComputerUse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistoryTypeLiteral {
    #[serde(rename = "history")]
    History,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpConnectionOriginLiteral {
    #[serde(rename = "service")]
    Service,
    #[serde(rename = "environment")]
    Environment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemoryTypeLiteral {
    #[serde(rename = "memory")]
    Memory,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCallingTypeLiteral
{
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearchTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchModeLiteral {
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "cached")]
    Cached,
    #[serde(rename = "live")]
    Live,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceAutomationsTypeLiteral {
    #[serde(rename = "automations")]
    Automations,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUseTypeLiteral {
    #[serde(rename = "computer_use")]
    ComputerUse,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceFunctionTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceHistoryTypeLiteral {
    #[serde(rename = "history")]
    History,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceMcpConnectionOriginLiteral {
    #[serde(rename = "service")]
    Service,
    #[serde(rename = "environment")]
    Environment,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceMcpTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceMemoryTypeLiteral {
    #[serde(rename = "memory")]
    Memory,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearchTypeLiteral {
    #[serde(rename = "tool_search")]
    ToolSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchContextSizeLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchModeLiteral {
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "cached")]
    Cached,
    #[serde(rename = "live")]
    Live,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTPTypeLiteral {
    #[serde(rename = "http")]
    Http,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdioTypeLiteral {
    #[serde(rename = "stdio")]
    Stdio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTPTypeLiteral {
    #[serde(rename = "http")]
    Http,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdioTypeLiteral {
    #[serde(rename = "stdio")]
    Stdio,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaResponsesBetaResponseItemListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaSummaryTextTypeLiteral {
    #[serde(rename = "summary_text")]
    SummaryText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaTextFormatParamTextFormatParamJSONSchemaTypeLiteral {
    #[serde(rename = "json_schema")]
    JsonSchema,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaTextFormatParamTextFormatParamTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaTextFormatTextFormatResourceJSONSchemaTypeLiteral {
    #[serde(rename = "json_schema")]
    JsonSchema,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaTextFormatTextFormatResourceTextTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsFileCitationAnnotationTypeLiteral {
    #[serde(rename = "file_citation")]
    FileCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsFileCitationDeltaAnnotationTypeLiteral {
    #[serde(rename = "file_citation")]
    FileCitation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsFilePathAnnotationTypeLiteral {
    #[serde(rename = "file_path")]
    FilePath,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsFilePathDeltaAnnotationTypeLiteral {
    #[serde(rename = "file_path")]
    FilePath,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageFileContentBlockParamTypeLiteral {
    #[serde(rename = "image_file")]
    ImageFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageFileContentBlockTypeLiteral {
    #[serde(rename = "image_file")]
    ImageFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageFileDeltaBlockTypeLiteral {
    #[serde(rename = "image_file")]
    ImageFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageFileDeltaDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageFileDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageFileParamDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageURLContentBlockParamTypeLiteral {
    #[serde(rename = "image_url")]
    ImageUrl,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageURLContentBlockTypeLiteral {
    #[serde(rename = "image_url")]
    ImageUrl,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageURLDeltaBlockTypeLiteral {
    #[serde(rename = "image_url")]
    ImageUrl,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageURLDeltaDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageURLDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsImageURLParamDetailLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "high")]
    High,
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
pub enum GenBetaThreadsRefusalContentBlockTypeLiteral {
    #[serde(rename = "refusal")]
    Refusal,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRefusalDeltaBlockTypeLiteral {
    #[serde(rename = "refusal")]
    Refusal,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRequiredActionFunctionToolCallTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsCodeInterpreterLogsTypeLiteral {
    #[serde(rename = "logs")]
    Logs,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsCodeInterpreterOutputImageTypeLiteral {
    #[serde(rename = "image")]
    Image,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsCodeInterpreterToolCallDeltaTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsCodeInterpreterToolCallTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsFileSearchToolCallDeltaTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptionsRankerLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default_2024_08_21")]
    Default20240821,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsFileSearchToolCallTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsFunctionToolCallDeltaTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsFunctionToolCallTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsMessageCreationStepDetailsTypeLiteral {
    #[serde(rename = "message_creation")]
    MessageCreation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsRunStepDeltaEventObjectLiteral {
    #[serde(rename = "thread.run.step.delta")]
    ThreadRunStepDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsRunStepDeltaMessageDeltaTypeLiteral {
    #[serde(rename = "message_creation")]
    MessageCreation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsToolCallDeltaObjectTypeLiteral {
    #[serde(rename = "tool_calls")]
    ToolCalls,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsRunsToolCallsStepDetailsTypeLiteral {
    #[serde(rename = "tool_calls")]
    ToolCalls,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsTextContentBlockParamTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsTextContentBlockTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaThreadsTextDeltaBlockTypeLiteral {
    #[serde(rename = "text")]
    Text,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaWebSearchActionWebSearchActionResourceFindInPageTypeLiteral {
    #[serde(rename = "find_in_page")]
    FindInPage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaWebSearchActionWebSearchActionResourceOpenPageTypeLiteral {
    #[serde(rename = "open_page")]
    OpenPage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaWebSearchActionWebSearchActionResourceOtherTypeLiteral {
    #[serde(rename = "other")]
    Other,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenBetaWebSearchActionWebSearchActionResourceSearchTypeLiteral {
    #[serde(rename = "search")]
    Search,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaAgentsVaultStatusFilterParamArm0Literal {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "archived")]
    Archived,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaAgentsVaultStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "archived")]
    Archived,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaChatkitChatSessionStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicBetaThreadsRunStatusLiteral {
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
pub enum PublicBetaThreadsRunsRunStepIncludeLiteral {
    #[serde(rename = "step_details.tool_calls[*].file_search.results[*].content")]
    StepDetailsToolCallsFileSearchResultsContent,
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
pub enum GenBetaThreadsRunsRunStepDeltaStepDetailsUnion {
    Alternative1(Box<GenBetaThreadsRunsRunStepDeltaMessageDelta>),
    Alternative2(Box<GenBetaThreadsRunsToolCallDeltaObject>),
}

impl<'de> Deserialize<'de> for GenBetaThreadsRunsRunStepDeltaStepDetailsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRunsRunStepDeltaMessageDelta>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRunsToolCallDeltaObject>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentsAutomationCreatedByUnion {
    Alternative1(Box<GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloper>),
    Alternative2(Box<GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgent>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsAutomationCreatedByUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloper>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgent>,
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
pub enum PublicBetaAgentsAutomationEnvironmentUnion {
    Alternative1(Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNone>),
    Alternative2(Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHosted>),
    Alternative3(Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHosted>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsAutomationEnvironmentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNone>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHosted>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHosted>,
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
pub enum PublicBetaAgentsAutomationTargetParamUnion {
    Alternative1(Box<GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSession>),
    Alternative2(Box<GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSession>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsAutomationTargetParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSession>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSession>,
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
pub enum PublicBetaAgentsAutomationTargetUnion {
    Alternative1(Box<GenBetaAgentsAutomationTargetAutomationTargetResourceNewSession>),
    Alternative2(Box<GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSession>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsAutomationTargetUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationTargetAutomationTargetResourceNewSession>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSession>,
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
pub enum PublicBetaAgentsAutomationUnion {
    Alternative1(Box<GenBetaAgentsPeriodicAutomation>),
    Alternative2(Box<GenBetaAgentsOneTimeAutomation>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsAutomationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentsPeriodicAutomation>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaAgentsOneTimeAutomation>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentsAutomationsAutomationInvocationSourceUnion {
    Alternative1(Box<GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManual>),
Alternative2(Box<GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomation>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsAutomationsAutomationInvocationSourceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManual>>(&value){return Ok(Self::Alternative1(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomation>>(&value){return Ok(Self::Alternative2(v));}
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentsVaultStatusFilterParamUnion {
    Alternative1(PublicBetaAgentsVaultStatusFilterParamArm0Literal),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultStatusFilterParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<PublicBetaAgentsVaultStatusFilterParamArm0Literal>(&value)
        {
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
pub enum PublicBetaAgentsVaultsCredentialAuthCreateParamUnion {
    Alternative1(Box<GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauth>),
Alternative2(Box<GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearer>),
Alternative3(Box<GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariable>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsCredentialAuthCreateParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauth>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearer>>(&value){return Ok(Self::Alternative2(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariable>>(&value){return Ok(Self::Alternative3(v));}
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentsVaultsCredentialAuthRotateParamUnion {
    Alternative1(Box<GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauth>),
Alternative2(Box<GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearer>),
Alternative3(Box<GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariable>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsCredentialAuthRotateParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauth>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearer>>(&value){return Ok(Self::Alternative2(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariable>>(&value){return Ok(Self::Alternative3(v));}
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentsVaultsCredentialAuthUnion {
    Alternative1(Box<GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauth>),
    Alternative2(Box<GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearer>),
    Alternative3(
        Box<GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariable>,
    ),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsCredentialAuthUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauth>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearer>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariable>,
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
pub enum PublicBetaAgentsVaultsCredentialNetworkingParamUnion {
    Alternative1(
        Box<GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestricted>,
    ),
    Alternative2(
        Box<GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimited>,
    ),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsCredentialNetworkingParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestricted>>(&value){return Ok(Self::Alternative1(v));}
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimited>,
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
pub enum PublicBetaAgentsVaultsCredentialNetworkingUnion {
    Alternative1(
        Box<GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestricted>,
    ),
    Alternative2(
        Box<GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimited>,
    ),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsCredentialNetworkingUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestricted>>(&value){return Ok(Self::Alternative1(v));}
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimited>,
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
pub enum PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamUnion {
    Alternative1(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNone>),
Alternative2(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasic>),
Alternative3(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPost>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNone>>(&value){return Ok(Self::Alternative1(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasic>>(&value){return Ok(Self::Alternative2(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPost>>(&value){return Ok(Self::Alternative3(v));}
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamUnion {
    Alternative1(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasic>),
Alternative2(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPost>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasic>>(&value){return Ok(Self::Alternative1(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPost>>(&value){return Ok(Self::Alternative2(v));}
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthUnion {
    Alternative1(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNone>),
Alternative2(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasic>),
Alternative3(Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPost>),
}

impl<'de> Deserialize<'de> for PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNone>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasic>>(&value){return Ok(Self::Alternative2(v));}
        if let Some(v)=TryUnionInput::<Box<GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPost>>(&value){return Ok(Self::Alternative3(v));}
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaHostedEnvironmentFileParamUnion {
    Alternative1(Box<GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileID>),
    Alternative2(Box<GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInline>),
}

impl<'de> Deserialize<'de> for PublicBetaHostedEnvironmentFileParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileID>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInline>,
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
pub enum PublicBetaHostedEnvironmentFileUnion {
    Alternative1(Box<GenBetaHostedEnvironmentFileID>),
    Alternative2(Box<GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInline>),
}

impl<'de> Deserialize<'de> for PublicBetaHostedEnvironmentFileUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaHostedEnvironmentFileID>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInline>,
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
pub enum PublicBetaHostedSkillParamUnion {
    Alternative1(Box<GenBetaHostedSkillParamHostedSkillParamSkillReference>),
    Alternative2(Box<GenBetaHostedSkillParamHostedSkillParamInline>),
}

impl<'de> Deserialize<'de> for PublicBetaHostedSkillParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaHostedSkillParamHostedSkillParamSkillReference>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaHostedSkillParamHostedSkillParamInline>>(&value)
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
pub enum PublicBetaHostedSkillUnion {
    Alternative1(Box<GenBetaHostedSkillReference>),
    Alternative2(Box<GenBetaHostedSkillHostedSkillResourceInline>),
}

impl<'de> Deserialize<'de> for PublicBetaHostedSkillUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaHostedSkillReference>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaHostedSkillHostedSkillResourceInline>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaInputContentParamUnion {
    Alternative1(Box<GenBetaInputContentParamInputContentParamInputText>),
    Alternative2(Box<GenBetaInputContentParamInputContentParamInputImage>),
}

impl<'de> Deserialize<'de> for PublicBetaInputContentParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaInputContentParamInputContentParamInputText>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaInputContentParamInputContentParamInputImage>>(&value)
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
pub enum PublicBetaInputContentUnion {
    Alternative1(Box<GenBetaInputContentInputContentResourceInputText>),
    Alternative2(Box<GenBetaInputContentInputContentResourceInputImage>),
}

impl<'de> Deserialize<'de> for PublicBetaInputContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaInputContentInputContentResourceInputText>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaInputContentInputContentResourceInputImage>>(&value)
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
pub enum PublicBetaMcpTransportParamUnion {
    Alternative1(Box<GenBetaMcpTransportParamMcpTransportConfigParamHTTP>),
    Alternative2(Box<GenBetaMcpTransportParamMcpTransportConfigParamStdio>),
}

impl<'de> Deserialize<'de> for PublicBetaMcpTransportParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaMcpTransportParamMcpTransportConfigParamHTTP>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaMcpTransportParamMcpTransportConfigParamStdio>>(&value)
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
pub enum PublicBetaMcpTransportUnion {
    Alternative1(Box<GenBetaMcpTransportMcpTransportResourceHTTP>),
    Alternative2(Box<GenBetaMcpTransportMcpTransportResourceStdio>),
}

impl<'de> Deserialize<'de> for PublicBetaMcpTransportUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaMcpTransportMcpTransportResourceHTTP>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaMcpTransportMcpTransportResourceStdio>>(&value)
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
pub enum PublicBetaPersistedAgentToolParamUnion {
    Alternative1(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunction>),
    Alternative2(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearch>),
    Alternative3(
        Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCalling>,
    ),
    Alternative4(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcp>),
    Alternative5(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearch>),
    Alternative6(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUse>),
    Alternative7(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomations>),
    Alternative8(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemory>),
    Alternative9(Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistory>),
}

impl<'de> Deserialize<'de> for PublicBetaPersistedAgentToolParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunction>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearch>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCalling>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcp>,
        >(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearch>,
        >(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUse>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomations>,
        >(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemory>,
        >(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistory>,
        >(&value)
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
pub enum PublicBetaPersistedAgentToolUnion {
    Alternative1(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceFunction>),
    Alternative2(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearch>),
    Alternative3(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCalling>),
    Alternative4(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceMcp>),
    Alternative5(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearch>),
    Alternative6(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUse>),
    Alternative7(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceAutomations>),
    Alternative8(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceMemory>),
    Alternative9(Box<GenBetaPersistedAgentToolPersistedAgentToolResourceHistory>),
}

impl<'de> Deserialize<'de> for PublicBetaPersistedAgentToolUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolPersistedAgentToolResourceFunction>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearch>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCalling>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaPersistedAgentToolPersistedAgentToolResourceMcp>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearch>,
        >(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUse>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedAgentToolPersistedAgentToolResourceAutomations>,
        >(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaPersistedAgentToolPersistedAgentToolResourceMemory>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaPersistedAgentToolPersistedAgentToolResourceHistory>>(&value)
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
pub enum PublicBetaPersistedMcpTransportParamUnion {
    Alternative1(Box<GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTP>),
    Alternative2(Box<GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdio>),
}

impl<'de> Deserialize<'de> for PublicBetaPersistedMcpTransportParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTP>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdio>,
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
pub enum PublicBetaPersistedMcpTransportUnion {
    Alternative1(Box<GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTP>),
    Alternative2(Box<GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdio>),
}

impl<'de> Deserialize<'de> for PublicBetaPersistedMcpTransportUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTP>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdio>,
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
pub enum PublicBetaTextFormatParamUnion {
    Alternative1(Box<GenBetaTextFormatParamTextFormatParamText>),
    Alternative2(Box<GenBetaTextFormatParamTextFormatParamJSONSchema>),
}

impl<'de> Deserialize<'de> for PublicBetaTextFormatParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaTextFormatParamTextFormatParamText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaTextFormatParamTextFormatParamJSONSchema>>(&value)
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
pub enum PublicBetaTextFormatUnion {
    Alternative1(Box<GenBetaTextFormatTextFormatResourceText>),
    Alternative2(Box<GenBetaTextFormatTextFormatResourceJSONSchema>),
}

impl<'de> Deserialize<'de> for PublicBetaTextFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaTextFormatTextFormatResourceText>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaTextFormatTextFormatResourceJSONSchema>>(&value)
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
pub enum PublicBetaThreadsAnnotationDeltaUnion {
    Alternative1(Box<GenBetaThreadsFileCitationDeltaAnnotation>),
    Alternative2(Box<GenBetaThreadsFilePathDeltaAnnotation>),
}

impl<'de> Deserialize<'de> for PublicBetaThreadsAnnotationDeltaUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsFileCitationDeltaAnnotation>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsFilePathDeltaAnnotation>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaThreadsAnnotationUnion {
    Alternative1(Box<GenBetaThreadsFileCitationAnnotation>),
    Alternative2(Box<GenBetaThreadsFilePathAnnotation>),
}

impl<'de> Deserialize<'de> for PublicBetaThreadsAnnotationUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsFileCitationAnnotation>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsFilePathAnnotation>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaThreadsMessageContentDeltaUnion {
    Alternative1(Box<GenBetaThreadsImageFileDeltaBlock>),
    Alternative2(Box<GenBetaThreadsTextDeltaBlock>),
    Alternative3(Box<GenBetaThreadsRefusalDeltaBlock>),
    Alternative4(Box<GenBetaThreadsImageURLDeltaBlock>),
}

impl<'de> Deserialize<'de> for PublicBetaThreadsMessageContentDeltaUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsImageFileDeltaBlock>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsTextDeltaBlock>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRefusalDeltaBlock>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsImageURLDeltaBlock>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaThreadsMessageContentPartParamUnion {
    Alternative1(Box<GenBetaThreadsImageFileContentBlockParam>),
    Alternative2(Box<GenBetaThreadsImageURLContentBlockParam>),
    Alternative3(Box<GenBetaThreadsTextContentBlockParam>),
}

impl<'de> Deserialize<'de> for PublicBetaThreadsMessageContentPartParamUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsImageFileContentBlockParam>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsImageURLContentBlockParam>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsTextContentBlockParam>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaThreadsMessageContentUnion {
    Alternative1(Box<GenBetaThreadsImageFileContentBlock>),
    Alternative2(Box<GenBetaThreadsImageURLContentBlock>),
    Alternative3(Box<GenBetaThreadsTextContentBlock>),
    Alternative4(Box<GenBetaThreadsRefusalContentBlock>),
}

impl<'de> Deserialize<'de> for PublicBetaThreadsMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsImageFileContentBlock>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsImageURLContentBlock>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsTextContentBlock>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRefusalContentBlock>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaThreadsRunsToolCallDeltaUnion {
    Alternative1(Box<GenBetaThreadsRunsCodeInterpreterToolCallDelta>),
    Alternative2(Box<GenBetaThreadsRunsFileSearchToolCallDelta>),
    Alternative3(Box<GenBetaThreadsRunsFunctionToolCallDelta>),
}

impl<'de> Deserialize<'de> for PublicBetaThreadsRunsToolCallDeltaUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaThreadsRunsCodeInterpreterToolCallDelta>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRunsFileSearchToolCallDelta>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRunsFunctionToolCallDelta>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaThreadsRunsToolCallUnion {
    Alternative1(Box<GenBetaThreadsRunsCodeInterpreterToolCall>),
    Alternative2(Box<GenBetaThreadsRunsFileSearchToolCall>),
    Alternative3(Box<GenBetaThreadsRunsFunctionToolCall>),
}

impl<'de> Deserialize<'de> for PublicBetaThreadsRunsToolCallUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRunsCodeInterpreterToolCall>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRunsFileSearchToolCall>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenBetaThreadsRunsFunctionToolCall>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicBetaWebSearchActionUnion {
    Alternative1(Box<GenBetaWebSearchActionWebSearchActionResourceSearch>),
    Alternative2(Box<GenBetaWebSearchActionWebSearchActionResourceOpenPage>),
    Alternative3(Box<GenBetaWebSearchActionWebSearchActionResourceFindInPage>),
    Alternative4(Box<GenBetaWebSearchActionWebSearchActionResourceOther>),
}

impl<'de> Deserialize<'de> for PublicBetaWebSearchActionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenBetaWebSearchActionWebSearchActionResourceSearch>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaWebSearchActionWebSearchActionResourceOpenPage>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaWebSearchActionWebSearchActionResourceFindInPage>>(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenBetaWebSearchActionWebSearchActionResourceOther>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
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
pub struct GenBetaAgentText {
    pub format: Value,
    pub verbosity: GenBetaAgentTextVerbosityLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationAgentConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    pub model: String,
    #[serde(rename = "multi_agent")]
    pub multiAgent: Box<GenBetaMultiAgentConfig>,
    pub reasoning: Box<GenBetaAgentReasoning>,
    #[serde(rename = "service_tier")]
    pub serviceTier: GenBetaAgentsAutomationAgentConfigServiceTierLiteral,
    pub text: Box<GenBetaAgentText>,
    pub tools: Vec<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compaction: Optional<Box<GenBetaAgentsAutomationAgentConfigCompaction>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub experimental: Optional<Box<GenBetaAgentsAutomationAgentConfigExperimental>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationAgentConfigCompaction {
    #[serde(rename = "async")]
    pub wireAsync: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationAgentConfigExperimental {
    #[serde(rename = "time_awareness")]
    pub timeAwareness: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgent {
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "tool_call_id")]
    pub toolCallId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloper {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloperTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNone {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNoneTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHosted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "capability_directories")]
    pub capabilityDirectories: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "container_size")]
    pub containerSize: Optional<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedContainerSizeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub desktop: Optional<Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedDesktop>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "environment_id")]
    pub environmentId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "environment_template_id")]
    pub environmentTemplateId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub files: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub network: Optional<Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetwork>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub packages: Optional<Box<GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedPackages>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub plugins: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub skills: Optional<Vec<Value>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedDesktop {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetwork {
    pub access: GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetworkAccessLiteral,
    #[serde(rename = "allowed_domains")]
    pub allowedDomains: Vec<String>,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedPackages {
    pub npm: Vec<String>,
    pub python: Vec<String>,
    pub system: Vec<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHosted {
    #[serde(rename = "capability_directories")]
    pub capabilityDirectories: Vec<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "environment_id"
    )]
    pub environmentId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHostedTypeLiteral,
    #[serde(rename = "workspace_directory")]
    pub workspaceDirectory: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSession {
    pub instructions: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSessionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationTargetAutomationTargetResourceNewSession {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub agent: Optional<Box<GenBetaAgentsAutomationAgentConfig>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "agent_id"
    )]
    pub agentId: Optional<String>,
    pub environment: Value,
    pub input: Vec<Value>,
    pub metadata: BTreeMap<String, String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationTargetAutomationTargetResourceNewSessionTypeLiteral,
    #[serde(rename = "vault_ids")]
    pub vaultIds: Vec<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSession {
    pub instructions: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSessionTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSession {
    pub environment: Value,
    pub input: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub agent:
        Omittable<Box<GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgent>>,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "agent_id"
    )]
    pub agentId: Omittable<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vault_ids"
    )]
    pub vaultIds: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgent {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub compaction: Optional<Value>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub experimental: Omittable<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub model: Omittable<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "multi_agent"
    )]
    pub multiAgent: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<
        GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgentServiceTierLiteral,
    >,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomation {
    pub automation: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomationTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManual {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManualTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariable {
    pub networking: Value,
    #[serde(rename = "secret_name")]
    pub secretName: String,
    #[serde(rename = "secret_value")]
    pub secretValue: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariableTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauth {
    #[serde(rename = "access_token")]
    pub accessToken: String,
    #[serde(rename = "mcp_server_url")]
    pub mcpServerUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "expires_at")]
    pub expiresAt: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refresh: Optional<Box<GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthRefresh>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthRefresh
{
    #[serde(rename = "client_id")]
    pub clientId: String,
    #[serde(rename = "refresh_token")]
    pub refreshToken: String,
    #[serde(rename = "token_endpoint")]
    pub tokenEndpoint: String,
    #[serde(rename = "token_endpoint_auth")]
    pub tokenEndpointAuth: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub resource: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub scope: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearer {
    pub token: String,
    #[serde(rename = "mcp_server_url")]
    pub mcpServerUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearerTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariable {
    #[serde(rename = "secret_value")]
    pub secretValue: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariableTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauth {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "access_token")]
    pub accessToken: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "expires_at")]
    pub expiresAt: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refresh: Optional<Box<GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthRefresh>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthRefresh
{
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "refresh_token"
    )]
    pub refreshToken: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub scope: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "token_endpoint_auth"
    )]
    pub tokenEndpointAuth: Optional<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearer {
    pub token: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearerTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariable {
    pub networking: Value,
    #[serde(rename = "secret_name")]
    pub secretName: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariableTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauth {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<String>,
    #[serde(rename = "mcp_server_url")]
    pub mcpServerUrl: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refresh:
        Optional<Box<GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthRefresh>>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthRefresh {
    #[serde(rename = "client_id")]
    pub clientId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub resource: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub scope: Optional<String>,
    #[serde(rename = "token_endpoint")]
    pub tokenEndpoint: String,
    #[serde(rename = "token_endpoint_auth")]
    pub tokenEndpointAuth: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearer {
    #[serde(rename = "mcp_server_url")]
    pub mcpServerUrl: String,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearerTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimited {
    #[serde(rename = "allowed_hosts")]
    pub allowedHosts: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimitedTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestricted {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestrictedTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimited {
    #[serde(rename = "allowed_hosts")]
    pub allowedHosts: Vec<String>,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimitedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestricted {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestrictedTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasic {
    #[serde(rename = "client_secret")]
    pub clientSecret: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPost {
    #[serde(rename = "client_secret")]
    pub clientSecret: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNone {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNoneTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasic {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasicTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPost {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPostTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNone {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNoneTypeLiteral,
#[serde(flatten)]
pub additional:BTreeMap<String,Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasic {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "client_secret")]
    pub clientSecret: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPost {
    #[serde(rename = "type")]
    pub wireType: GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "client_secret")]
    pub clientSecret: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatKitAttachment {
    pub id: String,
    #[serde(rename = "mime_type")]
    pub mimeType: String,
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "preview_url"
    )]
    pub previewUrl: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatKitAttachmentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatKitResponseOutputText {
    pub annotations: Vec<Value>,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaChatkitChatKitResponseOutputTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaChatkitChatKitThreadItemList {
    pub data: Vec<Value>,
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
    pub object: GenBetaChatkitChatKitThreadItemListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInline {
    pub id: String,
    pub path: String,
    #[serde(rename = "size_bytes")]
    pub sizeBytes: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInlineTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaHostedEnvironmentFileID {
    pub id: String,
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub path: String,
    #[serde(rename = "size_bytes")]
    pub sizeBytes: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedEnvironmentFileIDTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileID {
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileIDTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInline {
    pub data: String,
    pub path: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInlineTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaHostedSkillHostedSkillResourceInline {
    pub description: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedSkillHostedSkillResourceInlineTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaHostedSkillParamHostedSkillParamInline {
    pub description: String,
    pub name: String,
    pub source: Box<GenBetaInlineCapabilitySourceParam>,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedSkillParamHostedSkillParamInlineTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaHostedSkillParamHostedSkillParamSkillReference {
    #[serde(rename = "skill_id")]
    pub skillId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedSkillParamHostedSkillParamSkillReferenceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub version: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaHostedSkillReference {
    pub description: String,
    pub name: String,
    #[serde(rename = "skill_id")]
    pub skillId: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaHostedSkillReferenceTypeLiteral,
    pub version: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaInlineCapabilitySourceParam {
    pub data: String,
    #[serde(rename = "media_type")]
    pub mediaType: GenBetaInlineCapabilitySourceParamMediaTypeLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaInlineCapabilitySourceParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaInputContentInputContentResourceInputImage {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaInputContentInputContentResourceInputImageTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaInputContentInputContentResourceInputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaInputContentInputContentResourceInputTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaInputContentParamInputContentParamInputImage {
    #[serde(rename = "image_url")]
    pub imageUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaInputContentParamInputContentParamInputImageTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaInputContentParamInputContentParamInputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaInputContentParamInputContentParamInputTextTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaMcpTransportMcpTransportResourceHTTP {
    #[serde(rename = "server_url")]
    pub serverUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaMcpTransportMcpTransportResourceHTTPTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaMcpTransportMcpTransportResourceStdio {
    pub args: Vec<String>,
    pub command: String,
    pub cwd: String,
    #[serde(rename = "env_vars")]
    pub envVars: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaMcpTransportMcpTransportResourceStdioTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaMcpTransportParamMcpTransportConfigParamHTTP {
    #[serde(rename = "server_url")]
    pub serverUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaMcpTransportParamMcpTransportConfigParamHTTPTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub authorization: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub headers: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaMcpTransportParamMcpTransportConfigParamStdio {
    pub command: String,
    pub cwd: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaMcpTransportParamMcpTransportConfigParamStdioTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub args: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub env: Optional<BTreeMap<String, String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "env_vars"
    )]
    pub envVars: Optional<Vec<String>>,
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
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomations {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomationsTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUse {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUseTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "include_screenshots"
    )]
    pub includeScreenshots: Omittable<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunction {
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
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunctionTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Omittable::IsMissing",
        rename = "defer_loading"
    )]
    pub deferLoading: Omittable<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistory {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistoryTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "store_id"
    )]
    pub storeId: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcp {
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    pub transport: Value,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpTypeLiteral,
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
    pub connectionOrigin: Optional<
        GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpConnectionOriginLiteral,
    >,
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
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemory {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemoryTypeLiteral,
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
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCallingTypeLiteral,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub enabled: Omittable<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearch {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearchTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearch {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchTypeLiteral,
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
    pub contextSize: Optional<
        GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchContextSizeLiteral,
    >,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub location:
        Optional<Box<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchLocation>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode:
        Optional<GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchModeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchLocation {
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
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceAutomations {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceAutomationsTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUse {
    #[serde(rename = "include_screenshots")]
    pub includeScreenshots: bool,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUseTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceFunction {
    #[serde(rename = "defer_loading")]
    pub deferLoading: bool,
    pub description: String,
    pub name: String,
    pub parameters: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceFunctionTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "async")]
    pub wireAsync: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceHistory {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "store_id"
    )]
    pub storeId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceHistoryTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceMcp {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_tools"
    )]
    pub allowedTools: Optional<Vec<String>>,
    #[serde(rename = "connection_origin")]
    pub connectionOrigin:
        GenBetaPersistedAgentToolPersistedAgentToolResourceMcpConnectionOriginLiteral,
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
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceMcpTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceMemory {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "store_id"
    )]
    pub storeId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceMemoryTypeLiteral,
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
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCalling {
    pub enabled: bool,
    #[serde(rename = "type")]
    pub wireType:
        GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearch {
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearch {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_domains"
    )]
    pub allowedDomains: Optional<Vec<String>>,
    #[serde(rename = "context_size")]
    pub contextSize: GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchContextSizeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub location:
        Optional<Box<GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchLocation>>,
    pub mode: GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchModeLiteral,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchLocation {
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
pub struct GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTP {
    #[serde(rename = "server_url")]
    pub serverUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTPTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub headers: Optional<BTreeMap<String, String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdio {
    pub command: String,
    pub cwd: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdioTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub args: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "env_vars"
    )]
    pub envVars: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTP {
    pub headers: BTreeMap<String, String>,
    #[serde(rename = "server_url")]
    pub serverUrl: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTPTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdio {
    pub args: Vec<String>,
    pub command: String,
    pub cwd: String,
    #[serde(rename = "env_vars")]
    pub envVars: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdioTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaResponsesBetaResponseItemList {
    pub data: Vec<Value>,
    #[serde(rename = "first_id")]
    pub firstId: String,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(rename = "last_id")]
    pub lastId: String,
    pub object: GenBetaResponsesBetaResponseItemListObjectLiteral,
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
pub struct GenBetaSummaryText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaSummaryTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaTextFormatParamTextFormatParamJSONSchema {
    pub schema: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaTextFormatParamTextFormatParamJSONSchemaTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaTextFormatParamTextFormatParamText {
    #[serde(rename = "type")]
    pub wireType: GenBetaTextFormatParamTextFormatParamTextTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaTextFormatTextFormatResourceJSONSchema {
    pub schema: BTreeMap<String, Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaTextFormatTextFormatResourceJSONSchemaTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaTextFormatTextFormatResourceText {
    #[serde(rename = "type")]
    pub wireType: GenBetaTextFormatTextFormatResourceTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFileCitationAnnotation {
    #[serde(rename = "end_index")]
    pub endIndex: i64,
    #[serde(rename = "file_citation")]
    pub fileCitation: Box<GenBetaThreadsFileCitationAnnotationFileCitation>,
    #[serde(rename = "start_index")]
    pub startIndex: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsFileCitationAnnotationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFileCitationAnnotationFileCitation {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFileCitationDeltaAnnotation {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsFileCitationDeltaAnnotationTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "end_index"
    )]
    pub endIndex: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_citation"
    )]
    pub fileCitation: Optional<Box<GenBetaThreadsFileCitationDeltaAnnotationFileCitation>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "start_index"
    )]
    pub startIndex: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFileCitationDeltaAnnotationFileCitation {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quote: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFilePathAnnotation {
    #[serde(rename = "end_index")]
    pub endIndex: i64,
    #[serde(rename = "file_path")]
    pub filePath: Box<GenBetaThreadsFilePathAnnotationFilePath>,
    #[serde(rename = "start_index")]
    pub startIndex: i64,
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsFilePathAnnotationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFilePathAnnotationFilePath {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFilePathDeltaAnnotation {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsFilePathDeltaAnnotationTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "end_index"
    )]
    pub endIndex: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_path"
    )]
    pub filePath: Optional<Box<GenBetaThreadsFilePathDeltaAnnotationFilePath>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "start_index"
    )]
    pub startIndex: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsFilePathDeltaAnnotationFilePath {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageFile {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenBetaThreadsImageFileDetailLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageFileContentBlock {
    #[serde(rename = "image_file")]
    pub imageFile: Box<GenBetaThreadsImageFile>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsImageFileContentBlockTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaThreadsImageFileContentBlockParam {
    #[serde(rename = "image_file")]
    pub imageFile: Box<GenBetaThreadsImageFileParam>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsImageFileContentBlockParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageFileDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenBetaThreadsImageFileDeltaDetailLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageFileDeltaBlock {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsImageFileDeltaBlockTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_file"
    )]
    pub imageFile: Optional<Box<GenBetaThreadsImageFileDelta>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaThreadsImageFileParam {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub detail: Omittable<GenBetaThreadsImageFileParamDetailLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageURL {
    pub url: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenBetaThreadsImageURLDetailLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageURLContentBlock {
    #[serde(rename = "image_url")]
    pub imageUrl: Box<GenBetaThreadsImageURL>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsImageURLContentBlockTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaThreadsImageURLContentBlockParam {
    #[serde(rename = "image_url")]
    pub imageUrl: Box<GenBetaThreadsImageURLParam>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsImageURLContentBlockParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageURLDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub detail: Optional<GenBetaThreadsImageURLDeltaDetailLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsImageURLDeltaBlock {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsImageURLDeltaBlockTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_url"
    )]
    pub imageUrl: Optional<Box<GenBetaThreadsImageURLDelta>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaThreadsImageURLParam {
    pub url: String,
    #[serde(default, skip_serializing_if = "Omittable::IsMissing")]
    pub detail: Omittable<GenBetaThreadsImageURLParamDetailLiteral>,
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
pub struct GenBetaThreadsRefusalContentBlock {
    pub refusal: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRefusalContentBlockTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRefusalDeltaBlock {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRefusalDeltaBlockTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub refusal: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRequiredActionFunctionToolCall {
    pub id: String,
    pub function: Box<GenBetaThreadsRequiredActionFunctionToolCallFunction>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRequiredActionFunctionToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRequiredActionFunctionToolCallFunction {
    pub arguments: String,
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCodeInterpreterLogs {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsCodeInterpreterLogsTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub logs: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCodeInterpreterOutputImage {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsCodeInterpreterOutputImageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub image: Optional<Box<GenBetaThreadsRunsCodeInterpreterOutputImageImage>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCodeInterpreterOutputImageImage {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_id"
    )]
    pub fileId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCodeInterpreterToolCall {
    pub id: String,
    #[serde(rename = "code_interpreter")]
    pub codeInterpreter: Box<GenBetaThreadsRunsCodeInterpreterToolCallCodeInterpreter>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsCodeInterpreterToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCodeInterpreterToolCallCodeInterpreter {
    pub input: String,
    pub outputs: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCodeInterpreterToolCallDelta {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsCodeInterpreterToolCallDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "code_interpreter"
    )]
    pub codeInterpreter:
        Optional<Box<GenBetaThreadsRunsCodeInterpreterToolCallDeltaCodeInterpreter>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsCodeInterpreterToolCallDeltaCodeInterpreter {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub outputs: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFileSearchToolCall {
    pub id: String,
    #[serde(rename = "file_search")]
    pub fileSearch: Box<GenBetaThreadsRunsFileSearchToolCallFileSearch>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsFileSearchToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFileSearchToolCallDelta {
    #[serde(rename = "file_search")]
    pub fileSearch: Value,
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsFileSearchToolCallDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFileSearchToolCallFileSearch {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ranking_options"
    )]
    pub rankingOptions: Optional<Box<GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptions>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub results: Optional<Vec<Box<GenBetaThreadsRunsFileSearchToolCallFileSearchResult>>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptions {
    pub ranker: GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptionsRankerLiteral,
    #[serde(rename = "score_threshold")]
    pub scoreThreshold: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFileSearchToolCallFileSearchResult {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(rename = "file_name")]
    pub fileName: String,
    pub score: f64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFunctionToolCall {
    pub id: String,
    pub function: Box<GenBetaThreadsRunsFunctionToolCallFunction>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsFunctionToolCallTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFunctionToolCallDelta {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsFunctionToolCallDeltaTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub function: Optional<Box<GenBetaThreadsRunsFunctionToolCallDeltaFunction>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFunctionToolCallDeltaFunction {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub arguments: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsFunctionToolCallFunction {
    pub arguments: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsMessageCreationStepDetails {
    #[serde(rename = "message_creation")]
    pub messageCreation: Box<GenBetaThreadsRunsMessageCreationStepDetailsMessageCreation>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsMessageCreationStepDetailsTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsMessageCreationStepDetailsMessageCreation {
    #[serde(rename = "message_id")]
    pub messageId: String,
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
    pub stepDetails: Optional<GenBetaThreadsRunsRunStepDeltaStepDetailsUnion>,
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
pub struct GenBetaThreadsRunsRunStepDeltaMessageDelta {
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsRunStepDeltaMessageDeltaTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "message_creation"
    )]
    pub messageCreation: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsRunsToolCallDeltaObject {
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsToolCallDeltaObjectTypeLiteral,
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
pub struct GenBetaThreadsRunsToolCallsStepDetails {
    #[serde(rename = "tool_calls")]
    pub toolCalls: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsRunsToolCallsStepDetailsTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsText {
    pub annotations: Vec<Value>,
    pub value: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsTextContentBlock {
    pub text: Box<GenBetaThreadsText>,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsTextContentBlockTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenBetaThreadsTextContentBlockParam {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsTextContentBlockParamTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsTextDelta {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub annotations: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub value: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaThreadsTextDeltaBlock {
    pub index: i64,
    #[serde(rename = "type")]
    pub wireType: GenBetaThreadsTextDeltaBlockTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenBetaThreadsTextDelta>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaWebSearchActionWebSearchActionResourceFindInPage {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub pattern: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaWebSearchActionWebSearchActionResourceFindInPageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaWebSearchActionWebSearchActionResourceOpenPage {
    #[serde(rename = "type")]
    pub wireType: GenBetaWebSearchActionWebSearchActionResourceOpenPageTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub url: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaWebSearchActionWebSearchActionResourceOther {
    #[serde(rename = "type")]
    pub wireType: GenBetaWebSearchActionWebSearchActionResourceOtherTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenBetaWebSearchActionWebSearchActionResourceSearch {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub queries: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub query: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenBetaWebSearchActionWebSearchActionResourceSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicBetaAgentsAutomation = PublicBetaAgentsAutomationUnion;
pub type PublicBetaAgentsAutomationCreatedBy = PublicBetaAgentsAutomationCreatedByUnion;
pub type PublicBetaAgentsAutomationEnvironment = PublicBetaAgentsAutomationEnvironmentUnion;
pub type PublicBetaAgentsAutomationMetadataParam = BTreeMap<String, String>;
pub type PublicBetaAgentsAutomationTarget = PublicBetaAgentsAutomationTargetUnion;
pub type PublicBetaAgentsAutomationTargetParam = PublicBetaAgentsAutomationTargetParamUnion;
pub type PublicBetaAgentsAutomationsAutomationInvocationSource =
    PublicBetaAgentsAutomationsAutomationInvocationSourceUnion;
pub type PublicBetaAgentsVaultStatus = PublicBetaAgentsVaultStatusLiteral;
pub type PublicBetaAgentsVaultStatusFilterParam = PublicBetaAgentsVaultStatusFilterParamUnion;
pub type PublicBetaAgentsVaultsCredentialAuth = PublicBetaAgentsVaultsCredentialAuthUnion;
pub type PublicBetaAgentsVaultsCredentialAuthCreateParam =
    PublicBetaAgentsVaultsCredentialAuthCreateParamUnion;
pub type PublicBetaAgentsVaultsCredentialAuthRotateParam =
    PublicBetaAgentsVaultsCredentialAuthRotateParamUnion;
pub type PublicBetaAgentsVaultsCredentialNetworking =
    PublicBetaAgentsVaultsCredentialNetworkingUnion;
pub type PublicBetaAgentsVaultsCredentialNetworkingParam =
    PublicBetaAgentsVaultsCredentialNetworkingParamUnion;
pub type PublicBetaAgentsVaultsMcpOauthTokenEndpointAuth =
    PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthUnion;
pub type PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParam =
    PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamUnion;
pub type PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParam =
    PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamUnion;
pub type PublicBetaChatkitChatSessionStatus = PublicBetaChatkitChatSessionStatusLiteral;
pub type PublicBetaHostedEnvironmentFile = PublicBetaHostedEnvironmentFileUnion;
pub type PublicBetaHostedEnvironmentFileParam = PublicBetaHostedEnvironmentFileParamUnion;
pub type PublicBetaHostedSkill = PublicBetaHostedSkillUnion;
pub type PublicBetaHostedSkillParam = PublicBetaHostedSkillParamUnion;
pub type PublicBetaInputContent = PublicBetaInputContentUnion;
pub type PublicBetaInputContentParam = PublicBetaInputContentParamUnion;
pub type PublicBetaMcpTransport = PublicBetaMcpTransportUnion;
pub type PublicBetaMcpTransportParam = PublicBetaMcpTransportParamUnion;
pub type PublicBetaPersistedAgentTool = PublicBetaPersistedAgentToolUnion;
pub type PublicBetaPersistedAgentToolParam = PublicBetaPersistedAgentToolParamUnion;
pub type PublicBetaPersistedMcpTransport = PublicBetaPersistedMcpTransportUnion;
pub type PublicBetaPersistedMcpTransportParam = PublicBetaPersistedMcpTransportParamUnion;
pub type PublicBetaTextFormat = PublicBetaTextFormatUnion;
pub type PublicBetaTextFormatParam = PublicBetaTextFormatParamUnion;
pub type PublicBetaThreadsAnnotation = PublicBetaThreadsAnnotationUnion;
pub type PublicBetaThreadsAnnotationDelta = PublicBetaThreadsAnnotationDeltaUnion;
pub type PublicBetaThreadsMessageContent = PublicBetaThreadsMessageContentUnion;
pub type PublicBetaThreadsMessageContentDelta = PublicBetaThreadsMessageContentDeltaUnion;
pub type PublicBetaThreadsMessageContentPartParam = PublicBetaThreadsMessageContentPartParamUnion;
pub type PublicBetaThreadsRunStatus = PublicBetaThreadsRunStatusLiteral;
pub type PublicBetaThreadsRunsRunStepInclude = PublicBetaThreadsRunsRunStepIncludeLiteral;
pub type PublicBetaThreadsRunsToolCall = PublicBetaThreadsRunsToolCallUnion;
pub type PublicBetaThreadsRunsToolCallDelta = PublicBetaThreadsRunsToolCallDeltaUnion;
pub type PublicBetaWebSearchAction = PublicBetaWebSearchActionUnion;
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
impl std::fmt::Debug for GenBetaAgentReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentReasoningSummaryLiteral { .. }")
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
impl std::fmt::Debug for GenBetaAgentsAutomationAgentConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationAgentConfig { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationAgentConfigCompaction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationAgentConfigCompaction { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationAgentConfigExperimental {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationAgentConfigExperimental { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationAgentConfigServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationAgentConfigServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgent { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgentTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceAgentTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloper {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloper { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloperTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationCreatedByAutomationCreatedByResourceDeveloperTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNone {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNone { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceNoneTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHosted
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHosted { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedContainerSizeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedContainerSizeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedDesktop
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedDesktop { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetwork
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetwork { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetworkAccessLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedNetworkAccessLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedPackages
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedPackages { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceOpenAIHostedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHosted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHosted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHostedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationEnvironmentAutomationEnvironmentResourceSelfHostedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSession { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSessionTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationTargetAutomationTargetResourceExistingSessionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationTargetAutomationTargetResourceNewSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationTargetAutomationTargetResourceNewSession { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationTargetAutomationTargetResourceNewSessionTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationTargetAutomationTargetResourceNewSessionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSession { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSessionTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationTargetParamAutomationTargetParamExistingSessionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSession { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgent { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgentServiceTierLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionAgentServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsAutomationTargetParamAutomationTargetParamNewSessionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomation { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomation { .. }")} }
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomationTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceAutomationTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManual
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManual { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManualTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsAutomationsAutomationInvocationSourceAutomationInvocationSourceResourceManualTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsOneTimeAutomation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsOneTimeAutomation { .. }")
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
impl std::fmt::Debug for GenBetaAgentsPeriodicAutomation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsPeriodicAutomation { .. }")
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
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariable { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariable { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariableTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamEnvironmentVariableTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauth
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauth { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthRefresh
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthRefresh { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamMcpOauthTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearer
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearer { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearerTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthCreateParamCreateVaultCredentialAuthParamStaticBearerTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariable { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariable { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariableTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamEnvironmentVariableTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauth
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauth { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthRefresh
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthRefresh { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamMcpOauthTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearer
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearer { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearerTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialAuthRotateParamRotateVaultCredentialAuthParamStaticBearerTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariable
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariable { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariableTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceEnvironmentVariableTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauth {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauth { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthRefresh
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthRefresh { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceMcpOauthTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearer { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearerTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialAuthVaultCredentialAuthResourceStaticBearerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimited
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimited { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimitedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamLimitedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestricted
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestricted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestrictedTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialNetworkingParamVaultCredentialNetworkingParamUnrestrictedTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimited
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimited { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimitedTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceLimitedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestricted
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestricted { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestrictedTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsCredentialNetworkingVaultCredentialNetworkingResourceUnrestrictedTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasic { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasic { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPost { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPost { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNone { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNone { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNoneTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamCreateMcpOauthTokenEndpointAuthParamNoneTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasic { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasic { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasicTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretBasicTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPost { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPost { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPostTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceClientSecretPostTypeLiteral { .. }")} }
impl std::fmt::Debug
    for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNone
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNone { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNoneTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthMcpOauthTokenEndpointAuthResourceNoneTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasic { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasic { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretBasicTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPost { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPost { .. }")} }
impl std::fmt::Debug for GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamRotateMcpOauthTokenEndpointAuthParamClientSecretPostTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaChatkitChatKitAttachment {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitAttachment { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitAttachmentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitAttachmentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitResponseOutputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitResponseOutputText { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitResponseOutputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitResponseOutputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadItemList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadItemList { .. }")
    }
}
impl std::fmt::Debug for GenBetaChatkitChatKitThreadItemListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaChatkitChatKitThreadItemListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInline {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInline { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInlineTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaHostedEnvironmentFileHostedEnvironmentFileResourceInlineTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaHostedEnvironmentFileID {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedEnvironmentFileID { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedEnvironmentFileIDTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedEnvironmentFileIDTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileID {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileID { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileIDTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamFileIDTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInline {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInline { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInlineTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaHostedEnvironmentFileParamHostedEnvironmentFileParamInlineTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaHostedSkillHostedSkillResourceInline {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillHostedSkillResourceInline { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedSkillHostedSkillResourceInlineTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillHostedSkillResourceInlineTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedSkillParamHostedSkillParamInline {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillParamHostedSkillParamInline { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedSkillParamHostedSkillParamInlineTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillParamHostedSkillParamInlineTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedSkillParamHostedSkillParamSkillReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillParamHostedSkillParamSkillReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedSkillParamHostedSkillParamSkillReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillParamHostedSkillParamSkillReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedSkillReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillReference { .. }")
    }
}
impl std::fmt::Debug for GenBetaHostedSkillReferenceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaHostedSkillReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaInlineCapabilitySourceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInlineCapabilitySourceParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaInlineCapabilitySourceParamMediaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInlineCapabilitySourceParamMediaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaInlineCapabilitySourceParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInlineCapabilitySourceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentInputContentResourceInputImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentInputContentResourceInputImage { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentInputContentResourceInputImageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentInputContentResourceInputImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentInputContentResourceInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentInputContentResourceInputText { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentInputContentResourceInputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentInputContentResourceInputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentParamInputContentParamInputImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentParamInputContentParamInputImage { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentParamInputContentParamInputImageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentParamInputContentParamInputImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentParamInputContentParamInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentParamInputContentParamInputText { .. }")
    }
}
impl std::fmt::Debug for GenBetaInputContentParamInputContentParamInputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaInputContentParamInputContentParamInputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportMcpTransportResourceHTTP {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportMcpTransportResourceHTTP { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportMcpTransportResourceHTTPTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportMcpTransportResourceHTTPTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportMcpTransportResourceStdio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportMcpTransportResourceStdio { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportMcpTransportResourceStdioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportMcpTransportResourceStdioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportParamMcpTransportConfigParamHTTP {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportParamMcpTransportConfigParamHTTP { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportParamMcpTransportConfigParamHTTPTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportParamMcpTransportConfigParamHTTPTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportParamMcpTransportConfigParamStdio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportParamMcpTransportConfigParamStdio { .. }")
    }
}
impl std::fmt::Debug for GenBetaMcpTransportParamMcpTransportConfigParamStdioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaMcpTransportParamMcpTransportConfigParamStdioTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomations {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomations { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomationsTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamAutomationsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUse { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUseTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamComputerUseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunction { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunctionTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunctionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistory { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistoryTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamHistoryTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcp { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpConnectionOriginLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpConnectionOriginLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMcpTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemory { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemoryTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamMemoryTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCalling
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCallingTypeLiteral { fn fmt(&self,out:&mut std::fmt::Formatter<'_>)->std::fmt::Result{out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamProgrammaticToolCallingTypeLiteral { .. }")} }
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearch { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearchTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamToolSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearch { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchContextSizeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchContextSizeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchLocation
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchLocation { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchModeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamWebSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceAutomations {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceAutomations { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceAutomationsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceAutomationsTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUse { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceComputerUseTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceFunctionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceFunctionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceHistory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceHistory { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceHistoryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceHistoryTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceMcp { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolPersistedAgentToolResourceMcpConnectionOriginLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceMcpConnectionOriginLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceMcpTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceMcpTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceMemory {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceMemory { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceMemoryTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceMemoryTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCalling
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCalling { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCallingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceProgrammaticToolCallingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceToolSearchTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearch { .. }")
    }
}
impl std::fmt::Debug
    for GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchContextSizeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchContextSizeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchLocation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchLocation { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchModeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedAgentToolPersistedAgentToolResourceWebSearchTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTP {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTP { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTPTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamHTTPTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdio { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdioTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedMcpTransportParamPersistedMcpTransportConfigParamStdioTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTP {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTP { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTPTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedMcpTransportPersistedMcpTransportResourceHTTPTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdio { .. }")
    }
}
impl std::fmt::Debug for GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdioTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaPersistedMcpTransportPersistedMcpTransportResourceStdioTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaResponsesBetaResponseItemList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaResponsesBetaResponseItemList { .. }")
    }
}
impl std::fmt::Debug for GenBetaResponsesBetaResponseItemListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaResponsesBetaResponseItemListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaSessionError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaSessionError { .. }")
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
impl std::fmt::Debug for GenBetaTextFormatParamTextFormatParamJSONSchema {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatParamTextFormatParamJSONSchema { .. }")
    }
}
impl std::fmt::Debug for GenBetaTextFormatParamTextFormatParamJSONSchemaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatParamTextFormatParamJSONSchemaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaTextFormatParamTextFormatParamText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatParamTextFormatParamText { .. }")
    }
}
impl std::fmt::Debug for GenBetaTextFormatParamTextFormatParamTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatParamTextFormatParamTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaTextFormatTextFormatResourceJSONSchema {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatTextFormatResourceJSONSchema { .. }")
    }
}
impl std::fmt::Debug for GenBetaTextFormatTextFormatResourceJSONSchemaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatTextFormatResourceJSONSchemaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaTextFormatTextFormatResourceText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatTextFormatResourceText { .. }")
    }
}
impl std::fmt::Debug for GenBetaTextFormatTextFormatResourceTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaTextFormatTextFormatResourceTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFileCitationAnnotation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFileCitationAnnotation { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFileCitationAnnotationFileCitation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFileCitationAnnotationFileCitation { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFileCitationAnnotationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFileCitationAnnotationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFileCitationDeltaAnnotation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFileCitationDeltaAnnotation { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFileCitationDeltaAnnotationFileCitation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFileCitationDeltaAnnotationFileCitation { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFileCitationDeltaAnnotationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFileCitationDeltaAnnotationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFilePathAnnotation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFilePathAnnotation { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFilePathAnnotationFilePath {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFilePathAnnotationFilePath { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFilePathAnnotationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFilePathAnnotationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFilePathDeltaAnnotation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFilePathDeltaAnnotation { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFilePathDeltaAnnotationFilePath {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFilePathDeltaAnnotationFilePath { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsFilePathDeltaAnnotationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsFilePathDeltaAnnotationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFile { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileContentBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileContentBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileContentBlockParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileContentBlockParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileContentBlockParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileContentBlockParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileContentBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileContentBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileDeltaBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileDeltaBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileDeltaBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileDeltaBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileDeltaDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileDeltaDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageFileParamDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageFileParamDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURL {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURL { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLContentBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLContentBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLContentBlockParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLContentBlockParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLContentBlockParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLContentBlockParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLContentBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLContentBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLDeltaBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLDeltaBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLDeltaBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLDeltaBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLDeltaDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLDeltaDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLDetailLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsImageURLParamDetailLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsImageURLParamDetailLiteral { .. }")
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
impl std::fmt::Debug for GenBetaThreadsRefusalContentBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRefusalContentBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRefusalContentBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRefusalContentBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRefusalDeltaBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRefusalDeltaBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRefusalDeltaBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRefusalDeltaBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRequiredActionFunctionToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRequiredActionFunctionToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRequiredActionFunctionToolCallFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRequiredActionFunctionToolCallFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRequiredActionFunctionToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRequiredActionFunctionToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterLogs {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterLogs { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterLogsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterLogsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterOutputImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterOutputImage { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterOutputImageImage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterOutputImageImage { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterOutputImageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterOutputImageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterToolCallCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterToolCallCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterToolCallDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterToolCallDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterToolCallDeltaCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterToolCallDeltaCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterToolCallDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterToolCallDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsCodeInterpreterToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsCodeInterpreterToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFileSearchToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCallDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFileSearchToolCallDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCallDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFileSearchToolCallDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCallFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFileSearchToolCallFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptions { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptionsRankerLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenBetaThreadsRunsFileSearchToolCallFileSearchRankingOptionsRankerLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCallFileSearchResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFileSearchToolCallFileSearchResult { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFileSearchToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFileSearchToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFunctionToolCall {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFunctionToolCall { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFunctionToolCallDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFunctionToolCallDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFunctionToolCallDeltaFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFunctionToolCallDeltaFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFunctionToolCallDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFunctionToolCallDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFunctionToolCallFunction {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFunctionToolCallFunction { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsFunctionToolCallTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsFunctionToolCallTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsMessageCreationStepDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsMessageCreationStepDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsMessageCreationStepDetailsMessageCreation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsMessageCreationStepDetailsMessageCreation { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsMessageCreationStepDetailsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsMessageCreationStepDetailsTypeLiteral { .. }")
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
impl std::fmt::Debug for GenBetaThreadsRunsRunStepDeltaMessageDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepDeltaMessageDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepDeltaMessageDeltaTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepDeltaMessageDeltaTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsRunStepDeltaStepDetailsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsRunStepDeltaStepDetailsUnion { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsToolCallDeltaObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsToolCallDeltaObject { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsToolCallDeltaObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsToolCallDeltaObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsToolCallsStepDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsToolCallsStepDetails { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsRunsToolCallsStepDetailsTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsRunsToolCallsStepDetailsTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsText { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsTextContentBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsTextContentBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsTextContentBlockParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsTextContentBlockParam { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsTextContentBlockParamTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsTextContentBlockParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsTextContentBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsTextContentBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsTextDelta {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsTextDelta { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsTextDeltaBlock {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsTextDeltaBlock { .. }")
    }
}
impl std::fmt::Debug for GenBetaThreadsTextDeltaBlockTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaThreadsTextDeltaBlockTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceFindInPage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceFindInPage { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceFindInPageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceFindInPageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceOpenPage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceOpenPage { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceOpenPageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceOpenPageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceOther {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceOther { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceOtherTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceOtherTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceSearch { .. }")
    }
}
impl std::fmt::Debug for GenBetaWebSearchActionWebSearchActionResourceSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenBetaWebSearchActionWebSearchActionResourceSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsAutomationCreatedByUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsAutomationCreatedByUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsAutomationEnvironmentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsAutomationEnvironmentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsAutomationTargetParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsAutomationTargetParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsAutomationTargetUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsAutomationTargetUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsAutomationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsAutomationUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsAutomationsAutomationInvocationSourceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsAutomationsAutomationInvocationSourceUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultStatusFilterParamArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultStatusFilterParamArm0Literal { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultStatusFilterParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultStatusFilterParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsCredentialAuthCreateParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsCredentialAuthCreateParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsCredentialAuthRotateParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsCredentialAuthRotateParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsCredentialAuthUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsCredentialAuthUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsCredentialNetworkingParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsCredentialNetworkingParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsCredentialNetworkingUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsCredentialNetworkingUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaChatkitChatSessionStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaChatkitChatSessionStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaHostedEnvironmentFileParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaHostedEnvironmentFileParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaHostedEnvironmentFileUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaHostedEnvironmentFileUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaHostedSkillParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaHostedSkillParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaHostedSkillUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaHostedSkillUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaInputContentParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaInputContentParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaInputContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaInputContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaMcpTransportParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaMcpTransportParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaMcpTransportUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaMcpTransportUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaPersistedAgentToolParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaPersistedAgentToolParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaPersistedAgentToolUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaPersistedAgentToolUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaPersistedMcpTransportParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaPersistedMcpTransportParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaPersistedMcpTransportUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaPersistedMcpTransportUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaTextFormatParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaTextFormatParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaTextFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaTextFormatUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsAnnotationDeltaUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsAnnotationDeltaUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsAnnotationUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsAnnotationUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsMessageContentDeltaUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsMessageContentDeltaUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsMessageContentPartParamUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsMessageContentPartParamUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsRunStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsRunStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsRunsRunStepIncludeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsRunsRunStepIncludeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsRunsToolCallDeltaUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsRunsToolCallDeltaUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaThreadsRunsToolCallUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaThreadsRunsToolCallUnion { .. }")
    }
}
impl std::fmt::Debug for PublicBetaWebSearchActionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicBetaWebSearchActionUnion { .. }")
    }
}
