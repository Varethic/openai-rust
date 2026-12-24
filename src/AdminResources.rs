// Deterministic source-derived bindings; see docs/AdminRouteContracts.json.
use crate::IndexedRequestModule::{IndexedRoute, PrepareIndexed};
use crate::Models::Optional;
use crate::{Client, Error, IndexedList, IndexedNextPage, IndexedPage, IndexedRequest};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAdminAPIKeyCreateResponseObjectLiteral {
    #[serde(rename = "organization.admin_api_key")]
    OrganizationAdminApiKey,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAdminAPIKeyDeleteResponseObjectLiteral {
    #[serde(rename = "organization.admin_api_key.deleted")]
    OrganizationAdminApiKeyDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAdminAPIKeyObjectLiteral {
    #[serde(rename = "organization.admin_api_key")]
    OrganizationAdminApiKey,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAdminApiKeysListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAuditLogListResponseActorAPIKeyTypeLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "service_account")]
    ServiceAccount,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAuditLogListResponseActorTypeLiteral {
    #[serde(rename = "session")]
    Session,
    #[serde(rename = "api_key")]
    ApiKey,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAuditLogListResponseRoleBoundToResourceSourceLiteral {
    #[serde(rename = "role_toggle")]
    RoleToggle,
    #[serde(rename = "role_connector_update")]
    RoleConnectorUpdate,
    #[serde(rename = "role_delete")]
    RoleDelete,
    #[serde(rename = "workspace_permissions")]
    WorkspacePermissions,
    #[serde(rename = "connector_publish")]
    ConnectorPublish,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAuditLogListResponseRoleUnboundFromResourceSourceLiteral {
    #[serde(rename = "role_toggle")]
    RoleToggle,
    #[serde(rename = "role_connector_update")]
    RoleConnectorUpdate,
    #[serde(rename = "role_delete")]
    RoleDelete,
    #[serde(rename = "workspace_permissions")]
    WorkspacePermissions,
    #[serde(rename = "connector_publish")]
    ConnectorPublish,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAuditLogListResponseTypeLiteral {
    #[serde(rename = "api_key.created")]
    ApiKeyCreated,
    #[serde(rename = "api_key.updated")]
    ApiKeyUpdated,
    #[serde(rename = "api_key.deleted")]
    ApiKeyDeleted,
    #[serde(rename = "certificate.created")]
    CertificateCreated,
    #[serde(rename = "certificate.updated")]
    CertificateUpdated,
    #[serde(rename = "certificate.deleted")]
    CertificateDeleted,
    #[serde(rename = "certificates.activated")]
    CertificatesActivated,
    #[serde(rename = "certificates.deactivated")]
    CertificatesDeactivated,
    #[serde(rename = "checkpoint.permission.created")]
    CheckpointPermissionCreated,
    #[serde(rename = "checkpoint.permission.deleted")]
    CheckpointPermissionDeleted,
    #[serde(rename = "external_key.registered")]
    ExternalKeyRegistered,
    #[serde(rename = "external_key.removed")]
    ExternalKeyRemoved,
    #[serde(rename = "external_storage.registered")]
    ExternalStorageRegistered,
    #[serde(rename = "external_storage.removed")]
    ExternalStorageRemoved,
    #[serde(rename = "group.created")]
    GroupCreated,
    #[serde(rename = "group.updated")]
    GroupUpdated,
    #[serde(rename = "group.deleted")]
    GroupDeleted,
    #[serde(rename = "invite.sent")]
    InviteSent,
    #[serde(rename = "invite.accepted")]
    InviteAccepted,
    #[serde(rename = "invite.deleted")]
    InviteDeleted,
    #[serde(rename = "ip_allowlist.created")]
    IpAllowlistCreated,
    #[serde(rename = "ip_allowlist.updated")]
    IpAllowlistUpdated,
    #[serde(rename = "ip_allowlist.deleted")]
    IpAllowlistDeleted,
    #[serde(rename = "ip_allowlist.config.activated")]
    IpAllowlistConfigActivated,
    #[serde(rename = "ip_allowlist.config.deactivated")]
    IpAllowlistConfigDeactivated,
    #[serde(rename = "login.succeeded")]
    LoginSucceeded,
    #[serde(rename = "login.failed")]
    LoginFailed,
    #[serde(rename = "logout.succeeded")]
    LogoutSucceeded,
    #[serde(rename = "logout.failed")]
    LogoutFailed,
    #[serde(rename = "organization.updated")]
    OrganizationUpdated,
    #[serde(rename = "project.created")]
    ProjectCreated,
    #[serde(rename = "project.updated")]
    ProjectUpdated,
    #[serde(rename = "project.archived")]
    ProjectArchived,
    #[serde(rename = "project.deleted")]
    ProjectDeleted,
    #[serde(rename = "rate_limit.updated")]
    RateLimitUpdated,
    #[serde(rename = "rate_limit.deleted")]
    RateLimitDeleted,
    #[serde(rename = "resource.deleted")]
    ResourceDeleted,
    #[serde(rename = "tunnel.created")]
    TunnelCreated,
    #[serde(rename = "tunnel.updated")]
    TunnelUpdated,
    #[serde(rename = "tunnel.deleted")]
    TunnelDeleted,
    #[serde(rename = "workload_identity_provider.created")]
    WorkloadIdentityProviderCreated,
    #[serde(rename = "workload_identity_provider.updated")]
    WorkloadIdentityProviderUpdated,
    #[serde(rename = "workload_identity_provider.deleted")]
    WorkloadIdentityProviderDeleted,
    #[serde(rename = "workload_identity_provider_mapping.created")]
    WorkloadIdentityProviderMappingCreated,
    #[serde(rename = "workload_identity_provider_mapping.updated")]
    WorkloadIdentityProviderMappingUpdated,
    #[serde(rename = "workload_identity_provider_mapping.deleted")]
    WorkloadIdentityProviderMappingDeleted,
    #[serde(rename = "role.created")]
    RoleCreated,
    #[serde(rename = "role.updated")]
    RoleUpdated,
    #[serde(rename = "role.deleted")]
    RoleDeleted,
    #[serde(rename = "role.assignment.created")]
    RoleAssignmentCreated,
    #[serde(rename = "role.assignment.deleted")]
    RoleAssignmentDeleted,
    #[serde(rename = "role.bound_to_resource")]
    RoleBoundToResource,
    #[serde(rename = "role.unbound_from_resource")]
    RoleUnboundFromResource,
    #[serde(rename = "scim.enabled")]
    ScimEnabled,
    #[serde(rename = "scim.disabled")]
    ScimDisabled,
    #[serde(rename = "service_account.created")]
    ServiceAccountCreated,
    #[serde(rename = "service_account.updated")]
    ServiceAccountUpdated,
    #[serde(rename = "service_account.deleted")]
    ServiceAccountDeleted,
    #[serde(rename = "user.added")]
    UserAdded,
    #[serde(rename = "user.updated")]
    UserUpdated,
    #[serde(rename = "user.deleted")]
    UserDeleted,
    #[serde(rename = "tenant.metadata.updated")]
    TenantMetadataUpdated,
    #[serde(rename = "tenant.microsoft_entra_mapping.upserted")]
    TenantMicrosoftEntraMappingUpserted,
    #[serde(rename = "tenant.microsoft_entra_mapping.deleted")]
    TenantMicrosoftEntraMappingDeleted,
    #[serde(rename = "tenant.workload_identity.provider.created")]
    TenantWorkloadIdentityProviderCreated,
    #[serde(rename = "tenant.workload_identity.provider.updated")]
    TenantWorkloadIdentityProviderUpdated,
    #[serde(rename = "tenant.workload_identity.provider.archived")]
    TenantWorkloadIdentityProviderArchived,
    #[serde(rename = "tenant.workload_identity.mapping.created")]
    TenantWorkloadIdentityMappingCreated,
    #[serde(rename = "tenant.workload_identity.mapping.updated")]
    TenantWorkloadIdentityMappingUpdated,
    #[serde(rename = "tenant.workload_identity.mapping.archived")]
    TenantWorkloadIdentityMappingArchived,
    #[serde(rename = "tenant.workload_identity.binding.created")]
    TenantWorkloadIdentityBindingCreated,
    #[serde(rename = "tenant.workload_identity.principal.provisioned")]
    TenantWorkloadIdentityPrincipalProvisioned,
    #[serde(rename = "tenant.workload_identity.access_token.issued")]
    TenantWorkloadIdentityAccessTokenIssued,
    #[serde(rename = "tenant.admin_api_key.created")]
    TenantAdminApiKeyCreated,
    #[serde(rename = "tenant.admin_api_key.updated")]
    TenantAdminApiKeyUpdated,
    #[serde(rename = "tenant.admin_api_key.deleted")]
    TenantAdminApiKeyDeleted,
    #[serde(rename = "tenant.project_api_key.created")]
    TenantProjectApiKeyCreated,
    #[serde(rename = "tenant.trusted_access.business_verification.started")]
    TenantTrustedAccessBusinessVerificationStarted,
    #[serde(rename = "tenant.trusted_access.application.submitted")]
    TenantTrustedAccessApplicationSubmitted,
    #[serde(rename = "tenant.chatgpt_access_token.revoked")]
    TenantChatgptAccessTokenRevoked,
    #[serde(rename = "tenant.migration.completed")]
    TenantMigrationCompleted,
    #[serde(rename = "tenant.sso.migrated")]
    TenantSsoMigrated,
    #[serde(rename = "tenant.domains.migrated")]
    TenantDomainsMigrated,
    #[serde(rename = "tenant.sso_connection.created")]
    TenantSsoConnectionCreated,
    #[serde(rename = "tenant.sso_connection.updated")]
    TenantSsoConnectionUpdated,
    #[serde(rename = "tenant.sso_connection.deleted")]
    TenantSsoConnectionDeleted,
    #[serde(rename = "tenant.sso_connection.setup.started")]
    TenantSsoConnectionSetupStarted,
    #[serde(rename = "tenant.policy.created")]
    TenantPolicyCreated,
    #[serde(rename = "tenant.policy.updated")]
    TenantPolicyUpdated,
    #[serde(rename = "tenant.policy.deleted")]
    TenantPolicyDeleted,
    #[serde(rename = "tenant.policy.attached")]
    TenantPolicyAttached,
    #[serde(rename = "tenant.policy.detached")]
    TenantPolicyDetached,
    #[serde(rename = "tenant.principal_authentication_policy.resolved")]
    TenantPrincipalAuthenticationPolicyResolved,
    #[serde(rename = "tenant.scim.setup.started")]
    TenantScimSetupStarted,
    #[serde(rename = "tenant.scim.deletion.requested")]
    TenantScimDeletionRequested,
    #[serde(rename = "tenant.scim.directory.created")]
    TenantScimDirectoryCreated,
    #[serde(rename = "tenant.product_access_policy.updated")]
    TenantProductAccessPolicyUpdated,
    #[serde(rename = "tenant.resource_share_grant.created")]
    TenantResourceShareGrantCreated,
    #[serde(rename = "tenant.resource_share_grant.updated")]
    TenantResourceShareGrantUpdated,
    #[serde(rename = "tenant.resource_share_grant.accepted")]
    TenantResourceShareGrantAccepted,
    #[serde(rename = "tenant.resource_share_grant.declined")]
    TenantResourceShareGrantDeclined,
    #[serde(rename = "tenant.resource_share_grant.revoked")]
    TenantResourceShareGrantRevoked,
    #[serde(rename = "tenant.resource_share_grant.deleted")]
    TenantResourceShareGrantDeleted,
    #[serde(rename = "tenant.service_account.updated")]
    TenantServiceAccountUpdated,
    #[serde(rename = "tenant.service_account.deleted")]
    TenantServiceAccountDeleted,
    #[serde(rename = "tenant.service_account.token.revoked")]
    TenantServiceAccountTokenRevoked,
    #[serde(rename = "tenant.billing.overage_limit.updated")]
    TenantBillingOverageLimitUpdated,
    #[serde(rename = "tenant.billing.alerts.updated")]
    TenantBillingAlertsUpdated,
    #[serde(rename = "tenant.billing.info.updated")]
    TenantBillingInfoUpdated,
    #[serde(rename = "tenant.usage_limit.workspace.updated")]
    TenantUsageLimitWorkspaceUpdated,
    #[serde(rename = "tenant.usage_limit.group.updated")]
    TenantUsageLimitGroupUpdated,
    #[serde(rename = "tenant.usage_limit.user.updated")]
    TenantUsageLimitUserUpdated,
    #[serde(rename = "tenant.usage_limit.increase_request.updated")]
    TenantUsageLimitIncreaseRequestUpdated,
    #[serde(rename = "tenant.usage_limit.increase_request.resolved")]
    TenantUsageLimitIncreaseRequestResolved,
    #[serde(rename = "tenant.group.created")]
    TenantGroupCreated,
    #[serde(rename = "tenant.group.updated")]
    TenantGroupUpdated,
    #[serde(rename = "tenant.group.deleted")]
    TenantGroupDeleted,
    #[serde(rename = "tenant.group.member.added")]
    TenantGroupMemberAdded,
    #[serde(rename = "tenant.group.member.removed")]
    TenantGroupMemberRemoved,
    #[serde(rename = "tenant.migration_rollout.status.updated")]
    TenantMigrationRolloutStatusUpdated,
    #[serde(rename = "tenant.migration_rollout.tier.updated")]
    TenantMigrationRolloutTierUpdated,
    #[serde(rename = "tenant.role.metadata.updated")]
    TenantRoleMetadataUpdated,
    #[serde(rename = "tenant.custom_role.created")]
    TenantCustomRoleCreated,
    #[serde(rename = "tenant.custom_role.updated")]
    TenantCustomRoleUpdated,
    #[serde(rename = "tenant.custom_role.deleted")]
    TenantCustomRoleDeleted,
    #[serde(rename = "tenant.role_assignment.created")]
    TenantRoleAssignmentCreated,
    #[serde(rename = "tenant.role_assignment.deleted")]
    TenantRoleAssignmentDeleted,
    #[serde(rename = "tenant.resource_role_assignment.created")]
    TenantResourceRoleAssignmentCreated,
    #[serde(rename = "tenant.resource_role_assignment.deleted")]
    TenantResourceRoleAssignmentDeleted,
    #[serde(rename = "tenant.resource_access.updated")]
    TenantResourceAccessUpdated,
    #[serde(rename = "tenant.resource_access.deleted")]
    TenantResourceAccessDeleted,
    #[serde(rename = "tenant.ads_account.onboarding.redemption")]
    TenantAdsAccountOnboardingRedemption,
    #[serde(rename = "tenant.session_policy.created")]
    TenantSessionPolicyCreated,
    #[serde(rename = "tenant.session_policy.updated")]
    TenantSessionPolicyUpdated,
    #[serde(rename = "tenant.session_policy.deleted")]
    TenantSessionPolicyDeleted,
    #[serde(rename = "tenant.session_revocation.started")]
    TenantSessionRevocationStarted,
    #[serde(rename = "tenant.third_party_app_policy.updated")]
    TenantThirdPartyAppPolicyUpdated,
    #[serde(rename = "tenant.user.added")]
    TenantUserAdded,
    #[serde(rename = "tenant.user.updated")]
    TenantUserUpdated,
    #[serde(rename = "tenant.user.removed")]
    TenantUserRemoved,
    #[serde(rename = "tenant.user.looked_up")]
    TenantUserLookedUp,
    #[serde(rename = "tenant.user.invited")]
    TenantUserInvited,
    #[serde(rename = "tenant.membership.revoked")]
    TenantMembershipRevoked,
    #[serde(rename = "tenant.api_organization_invite.upserted")]
    TenantApiOrganizationInviteUpserted,
    #[serde(rename = "tenant.api_organization_invite.deleted")]
    TenantApiOrganizationInviteDeleted,
    #[serde(rename = "tenant.chatgpt_workspace_invite.upserted")]
    TenantChatgptWorkspaceInviteUpserted,
    #[serde(rename = "tenant.membership.accepted")]
    TenantMembershipAccepted,
    #[serde(rename = "tenant.membership.declined")]
    TenantMembershipDeclined,
    #[serde(rename = "tenant.workspace_invite_email_settings.updated")]
    TenantWorkspaceInviteEmailSettingsUpdated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAuditLogsListRequestEventTypesItemLiteral {
    #[serde(rename = "api_key.created")]
    ApiKeyCreated,
    #[serde(rename = "api_key.updated")]
    ApiKeyUpdated,
    #[serde(rename = "api_key.deleted")]
    ApiKeyDeleted,
    #[serde(rename = "certificate.created")]
    CertificateCreated,
    #[serde(rename = "certificate.updated")]
    CertificateUpdated,
    #[serde(rename = "certificate.deleted")]
    CertificateDeleted,
    #[serde(rename = "certificates.activated")]
    CertificatesActivated,
    #[serde(rename = "certificates.deactivated")]
    CertificatesDeactivated,
    #[serde(rename = "checkpoint.permission.created")]
    CheckpointPermissionCreated,
    #[serde(rename = "checkpoint.permission.deleted")]
    CheckpointPermissionDeleted,
    #[serde(rename = "external_key.registered")]
    ExternalKeyRegistered,
    #[serde(rename = "external_key.removed")]
    ExternalKeyRemoved,
    #[serde(rename = "external_storage.registered")]
    ExternalStorageRegistered,
    #[serde(rename = "external_storage.removed")]
    ExternalStorageRemoved,
    #[serde(rename = "group.created")]
    GroupCreated,
    #[serde(rename = "group.updated")]
    GroupUpdated,
    #[serde(rename = "group.deleted")]
    GroupDeleted,
    #[serde(rename = "invite.sent")]
    InviteSent,
    #[serde(rename = "invite.accepted")]
    InviteAccepted,
    #[serde(rename = "invite.deleted")]
    InviteDeleted,
    #[serde(rename = "ip_allowlist.created")]
    IpAllowlistCreated,
    #[serde(rename = "ip_allowlist.updated")]
    IpAllowlistUpdated,
    #[serde(rename = "ip_allowlist.deleted")]
    IpAllowlistDeleted,
    #[serde(rename = "ip_allowlist.config.activated")]
    IpAllowlistConfigActivated,
    #[serde(rename = "ip_allowlist.config.deactivated")]
    IpAllowlistConfigDeactivated,
    #[serde(rename = "login.succeeded")]
    LoginSucceeded,
    #[serde(rename = "login.failed")]
    LoginFailed,
    #[serde(rename = "logout.succeeded")]
    LogoutSucceeded,
    #[serde(rename = "logout.failed")]
    LogoutFailed,
    #[serde(rename = "organization.updated")]
    OrganizationUpdated,
    #[serde(rename = "project.created")]
    ProjectCreated,
    #[serde(rename = "project.updated")]
    ProjectUpdated,
    #[serde(rename = "project.archived")]
    ProjectArchived,
    #[serde(rename = "project.deleted")]
    ProjectDeleted,
    #[serde(rename = "rate_limit.updated")]
    RateLimitUpdated,
    #[serde(rename = "rate_limit.deleted")]
    RateLimitDeleted,
    #[serde(rename = "resource.deleted")]
    ResourceDeleted,
    #[serde(rename = "tunnel.created")]
    TunnelCreated,
    #[serde(rename = "tunnel.updated")]
    TunnelUpdated,
    #[serde(rename = "tunnel.deleted")]
    TunnelDeleted,
    #[serde(rename = "workload_identity_provider.created")]
    WorkloadIdentityProviderCreated,
    #[serde(rename = "workload_identity_provider.updated")]
    WorkloadIdentityProviderUpdated,
    #[serde(rename = "workload_identity_provider.deleted")]
    WorkloadIdentityProviderDeleted,
    #[serde(rename = "workload_identity_provider_mapping.created")]
    WorkloadIdentityProviderMappingCreated,
    #[serde(rename = "workload_identity_provider_mapping.updated")]
    WorkloadIdentityProviderMappingUpdated,
    #[serde(rename = "workload_identity_provider_mapping.deleted")]
    WorkloadIdentityProviderMappingDeleted,
    #[serde(rename = "role.created")]
    RoleCreated,
    #[serde(rename = "role.updated")]
    RoleUpdated,
    #[serde(rename = "role.deleted")]
    RoleDeleted,
    #[serde(rename = "role.assignment.created")]
    RoleAssignmentCreated,
    #[serde(rename = "role.assignment.deleted")]
    RoleAssignmentDeleted,
    #[serde(rename = "role.bound_to_resource")]
    RoleBoundToResource,
    #[serde(rename = "role.unbound_from_resource")]
    RoleUnboundFromResource,
    #[serde(rename = "scim.enabled")]
    ScimEnabled,
    #[serde(rename = "scim.disabled")]
    ScimDisabled,
    #[serde(rename = "service_account.created")]
    ServiceAccountCreated,
    #[serde(rename = "service_account.updated")]
    ServiceAccountUpdated,
    #[serde(rename = "service_account.deleted")]
    ServiceAccountDeleted,
    #[serde(rename = "user.added")]
    UserAdded,
    #[serde(rename = "user.updated")]
    UserUpdated,
    #[serde(rename = "user.deleted")]
    UserDeleted,
    #[serde(rename = "tenant.metadata.updated")]
    TenantMetadataUpdated,
    #[serde(rename = "tenant.microsoft_entra_mapping.upserted")]
    TenantMicrosoftEntraMappingUpserted,
    #[serde(rename = "tenant.microsoft_entra_mapping.deleted")]
    TenantMicrosoftEntraMappingDeleted,
    #[serde(rename = "tenant.workload_identity.provider.created")]
    TenantWorkloadIdentityProviderCreated,
    #[serde(rename = "tenant.workload_identity.provider.updated")]
    TenantWorkloadIdentityProviderUpdated,
    #[serde(rename = "tenant.workload_identity.provider.archived")]
    TenantWorkloadIdentityProviderArchived,
    #[serde(rename = "tenant.workload_identity.mapping.created")]
    TenantWorkloadIdentityMappingCreated,
    #[serde(rename = "tenant.workload_identity.mapping.updated")]
    TenantWorkloadIdentityMappingUpdated,
    #[serde(rename = "tenant.workload_identity.mapping.archived")]
    TenantWorkloadIdentityMappingArchived,
    #[serde(rename = "tenant.workload_identity.binding.created")]
    TenantWorkloadIdentityBindingCreated,
    #[serde(rename = "tenant.workload_identity.principal.provisioned")]
    TenantWorkloadIdentityPrincipalProvisioned,
    #[serde(rename = "tenant.workload_identity.access_token.issued")]
    TenantWorkloadIdentityAccessTokenIssued,
    #[serde(rename = "tenant.admin_api_key.created")]
    TenantAdminApiKeyCreated,
    #[serde(rename = "tenant.admin_api_key.updated")]
    TenantAdminApiKeyUpdated,
    #[serde(rename = "tenant.admin_api_key.deleted")]
    TenantAdminApiKeyDeleted,
    #[serde(rename = "tenant.project_api_key.created")]
    TenantProjectApiKeyCreated,
    #[serde(rename = "tenant.trusted_access.business_verification.started")]
    TenantTrustedAccessBusinessVerificationStarted,
    #[serde(rename = "tenant.trusted_access.application.submitted")]
    TenantTrustedAccessApplicationSubmitted,
    #[serde(rename = "tenant.chatgpt_access_token.revoked")]
    TenantChatgptAccessTokenRevoked,
    #[serde(rename = "tenant.migration.completed")]
    TenantMigrationCompleted,
    #[serde(rename = "tenant.sso.migrated")]
    TenantSsoMigrated,
    #[serde(rename = "tenant.domains.migrated")]
    TenantDomainsMigrated,
    #[serde(rename = "tenant.sso_connection.created")]
    TenantSsoConnectionCreated,
    #[serde(rename = "tenant.sso_connection.updated")]
    TenantSsoConnectionUpdated,
    #[serde(rename = "tenant.sso_connection.deleted")]
    TenantSsoConnectionDeleted,
    #[serde(rename = "tenant.sso_connection.setup.started")]
    TenantSsoConnectionSetupStarted,
    #[serde(rename = "tenant.policy.created")]
    TenantPolicyCreated,
    #[serde(rename = "tenant.policy.updated")]
    TenantPolicyUpdated,
    #[serde(rename = "tenant.policy.deleted")]
    TenantPolicyDeleted,
    #[serde(rename = "tenant.policy.attached")]
    TenantPolicyAttached,
    #[serde(rename = "tenant.policy.detached")]
    TenantPolicyDetached,
    #[serde(rename = "tenant.principal_authentication_policy.resolved")]
    TenantPrincipalAuthenticationPolicyResolved,
    #[serde(rename = "tenant.scim.setup.started")]
    TenantScimSetupStarted,
    #[serde(rename = "tenant.scim.deletion.requested")]
    TenantScimDeletionRequested,
    #[serde(rename = "tenant.scim.directory.created")]
    TenantScimDirectoryCreated,
    #[serde(rename = "tenant.product_access_policy.updated")]
    TenantProductAccessPolicyUpdated,
    #[serde(rename = "tenant.resource_share_grant.created")]
    TenantResourceShareGrantCreated,
    #[serde(rename = "tenant.resource_share_grant.updated")]
    TenantResourceShareGrantUpdated,
    #[serde(rename = "tenant.resource_share_grant.accepted")]
    TenantResourceShareGrantAccepted,
    #[serde(rename = "tenant.resource_share_grant.declined")]
    TenantResourceShareGrantDeclined,
    #[serde(rename = "tenant.resource_share_grant.revoked")]
    TenantResourceShareGrantRevoked,
    #[serde(rename = "tenant.resource_share_grant.deleted")]
    TenantResourceShareGrantDeleted,
    #[serde(rename = "tenant.service_account.updated")]
    TenantServiceAccountUpdated,
    #[serde(rename = "tenant.service_account.deleted")]
    TenantServiceAccountDeleted,
    #[serde(rename = "tenant.service_account.token.revoked")]
    TenantServiceAccountTokenRevoked,
    #[serde(rename = "tenant.billing.overage_limit.updated")]
    TenantBillingOverageLimitUpdated,
    #[serde(rename = "tenant.billing.alerts.updated")]
    TenantBillingAlertsUpdated,
    #[serde(rename = "tenant.billing.info.updated")]
    TenantBillingInfoUpdated,
    #[serde(rename = "tenant.usage_limit.workspace.updated")]
    TenantUsageLimitWorkspaceUpdated,
    #[serde(rename = "tenant.usage_limit.group.updated")]
    TenantUsageLimitGroupUpdated,
    #[serde(rename = "tenant.usage_limit.user.updated")]
    TenantUsageLimitUserUpdated,
    #[serde(rename = "tenant.usage_limit.increase_request.updated")]
    TenantUsageLimitIncreaseRequestUpdated,
    #[serde(rename = "tenant.usage_limit.increase_request.resolved")]
    TenantUsageLimitIncreaseRequestResolved,
    #[serde(rename = "tenant.group.created")]
    TenantGroupCreated,
    #[serde(rename = "tenant.group.updated")]
    TenantGroupUpdated,
    #[serde(rename = "tenant.group.deleted")]
    TenantGroupDeleted,
    #[serde(rename = "tenant.group.member.added")]
    TenantGroupMemberAdded,
    #[serde(rename = "tenant.group.member.removed")]
    TenantGroupMemberRemoved,
    #[serde(rename = "tenant.migration_rollout.status.updated")]
    TenantMigrationRolloutStatusUpdated,
    #[serde(rename = "tenant.migration_rollout.tier.updated")]
    TenantMigrationRolloutTierUpdated,
    #[serde(rename = "tenant.role.metadata.updated")]
    TenantRoleMetadataUpdated,
    #[serde(rename = "tenant.custom_role.created")]
    TenantCustomRoleCreated,
    #[serde(rename = "tenant.custom_role.updated")]
    TenantCustomRoleUpdated,
    #[serde(rename = "tenant.custom_role.deleted")]
    TenantCustomRoleDeleted,
    #[serde(rename = "tenant.role_assignment.created")]
    TenantRoleAssignmentCreated,
    #[serde(rename = "tenant.role_assignment.deleted")]
    TenantRoleAssignmentDeleted,
    #[serde(rename = "tenant.resource_role_assignment.created")]
    TenantResourceRoleAssignmentCreated,
    #[serde(rename = "tenant.resource_role_assignment.deleted")]
    TenantResourceRoleAssignmentDeleted,
    #[serde(rename = "tenant.resource_access.updated")]
    TenantResourceAccessUpdated,
    #[serde(rename = "tenant.resource_access.deleted")]
    TenantResourceAccessDeleted,
    #[serde(rename = "tenant.ads_account.onboarding.redemption")]
    TenantAdsAccountOnboardingRedemption,
    #[serde(rename = "tenant.session_policy.created")]
    TenantSessionPolicyCreated,
    #[serde(rename = "tenant.session_policy.updated")]
    TenantSessionPolicyUpdated,
    #[serde(rename = "tenant.session_policy.deleted")]
    TenantSessionPolicyDeleted,
    #[serde(rename = "tenant.session_revocation.started")]
    TenantSessionRevocationStarted,
    #[serde(rename = "tenant.third_party_app_policy.updated")]
    TenantThirdPartyAppPolicyUpdated,
    #[serde(rename = "tenant.user.added")]
    TenantUserAdded,
    #[serde(rename = "tenant.user.updated")]
    TenantUserUpdated,
    #[serde(rename = "tenant.user.removed")]
    TenantUserRemoved,
    #[serde(rename = "tenant.user.looked_up")]
    TenantUserLookedUp,
    #[serde(rename = "tenant.user.invited")]
    TenantUserInvited,
    #[serde(rename = "tenant.membership.revoked")]
    TenantMembershipRevoked,
    #[serde(rename = "tenant.api_organization_invite.upserted")]
    TenantApiOrganizationInviteUpserted,
    #[serde(rename = "tenant.api_organization_invite.deleted")]
    TenantApiOrganizationInviteDeleted,
    #[serde(rename = "tenant.chatgpt_workspace_invite.upserted")]
    TenantChatgptWorkspaceInviteUpserted,
    #[serde(rename = "tenant.membership.accepted")]
    TenantMembershipAccepted,
    #[serde(rename = "tenant.membership.declined")]
    TenantMembershipDeclined,
    #[serde(rename = "tenant.workspace_invite_email_settings.updated")]
    TenantWorkspaceInviteEmailSettingsUpdated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCertificateActivateResponseObjectLiteral {
    #[serde(rename = "organization.certificate")]
    OrganizationCertificate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCertificateDeactivateResponseObjectLiteral {
    #[serde(rename = "organization.certificate")]
    OrganizationCertificate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCertificateDeleteResponseObjectLiteral {
    #[serde(rename = "certificate.deleted")]
    CertificateDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCertificateListResponseObjectLiteral {
    #[serde(rename = "organization.certificate")]
    OrganizationCertificate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCertificateObjectLiteral {
    #[serde(rename = "certificate")]
    Certificate,
    #[serde(rename = "organization.certificate")]
    OrganizationCertificate,
    #[serde(rename = "organization.project.certificate")]
    OrganizationProjectCertificate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCertificatesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCertificatesRetrieveRequestIncludeItemLiteral {
    #[serde(rename = "content")]
    Content,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationDataRetentionUpdateRequestRetentionTypeLiteral {
    #[serde(rename = "zero_data_retention")]
    ZeroDataRetention,
    #[serde(rename = "modified_abuse_monitoring")]
    ModifiedAbuseMonitoring,
    #[serde(rename = "enhanced_zero_data_retention")]
    EnhancedZeroDataRetention,
    #[serde(rename = "enhanced_modified_abuse_monitoring")]
    EnhancedModifiedAbuseMonitoring,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm0Literal
{
    #[serde(rename = "ekm")]
    Ekm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm1Literal
{
    #[serde(rename = "psp_decryption")]
    PspDecryption,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsTypeLiteral
{
    #[serde(rename = "aws")]
    Aws,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm0Literal
{
    #[serde(rename = "ekm")]
    Ekm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm1Literal
{
    #[serde(rename = "psp_decryption")]
    PspDecryption,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzureTypeLiteral
{
    #[serde(rename = "azure")]
    Azure,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm0Literal
{
    #[serde(rename = "ekm")]
    Ekm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm1Literal
{
    #[serde(rename = "psp_decryption")]
    PspDecryption,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpTypeLiteral
{
    #[serde(rename = "gcp")]
    Gcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm0Literal
{
    #[serde(rename = "ekm")]
    Ekm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm1Literal
{
    #[serde(rename = "psp_decryption")]
    PspDecryption,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciTypeLiteral
{
    #[serde(rename = "oci")]
    Oci,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeyPurposeLiteral {
    #[serde(rename = "ekm")]
    Ekm,
    #[serde(rename = "psp_decryption")]
    PspDecryption,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeysCreateRequestPurposeArm0Literal {
    #[serde(rename = "ekm")]
    Ekm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeysCreateRequestPurposeArm1Literal {
    #[serde(rename = "psp_decryption")]
    PspDecryption,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeysCreateRequestTypeLiteral {
    #[serde(rename = "aws")]
    Aws,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeysListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalKeysListRequestPurposeLiteral {
    #[serde(rename = "ekm")]
    Ekm,
    #[serde(rename = "psp_decryption")]
    PspDecryption,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalStorageConfigurationObjectLiteral {
    #[serde(rename = "organization.external_storage")]
    OrganizationExternalStorage,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalStorageConfigurationStatusLiteral {
    #[serde(rename = "pending")]
    Pending,
    #[serde(rename = "validated")]
    Validated,
    #[serde(rename = "degraded")]
    Degraded,
    #[serde(rename = "unhealthy")]
    Unhealthy,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalStorageDeletedObjectLiteral {
    #[serde(rename = "organization.external_storage.deleted")]
    OrganizationExternalStorageDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationExternalStorageListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupDeleteResponseObjectLiteral {
    #[serde(rename = "group.deleted")]
    GroupDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupGroupTypeLiteral {
    #[serde(rename = "group")]
    Group,
    #[serde(rename = "tenant_group")]
    TenantGroup,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsRoleCreateResponseGroupObjectLiteral {
    #[serde(rename = "group")]
    Group,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsRoleCreateResponseObjectLiteral {
    #[serde(rename = "group.role")]
    GroupRole,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsRolesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsUserCreateResponseObjectLiteral {
    #[serde(rename = "group.user")]
    GroupUser,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsUserDeleteResponseObjectLiteral {
    #[serde(rename = "group.user.deleted")]
    GroupUserDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsUserRetrieveResponseUserTypeLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "tenant_user")]
    TenantUser,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGroupsUsersListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "scale")]
    Scale,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "scale")]
    Scale,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthAlertRulesListRequestTypeLiteral {
    #[serde(rename = "error_rate")]
    ErrorRate,
    #[serde(rename = "prompt_cache_hit_rate")]
    PromptCacheHitRate,
    #[serde(rename = "rate_limit_utilization")]
    RateLimitUtilization,
    #[serde(rename = "service_tier_fallback_rate")]
    ServiceTierFallbackRate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthDeletedHealthAlertRuleObjectLiteral {
    #[serde(rename = "health.alert_rule.deleted")]
    HealthAlertRuleDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthHealthAlertObjectLiteral {
    #[serde(rename = "health.alert")]
    HealthAlert,
    #[serde(rename = "service_health.alert")]
    ServiceHealthAlert,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthHealthAlertRuleFiltersServiceTiersItemLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "scale")]
    Scale,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthHealthAlertRuleObjectLiteral {
    #[serde(rename = "health.alert_rule")]
    HealthAlertRule,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationHealthHealthAlertTypeLiteral {
    #[serde(rename = "triggered")]
    Triggered,
    #[serde(rename = "resolved")]
    Resolved,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationInviteCreateParamsProjectRoleLiteral {
    #[serde(rename = "member")]
    Member,
    #[serde(rename = "owner")]
    Owner,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationInviteDeleteResponseObjectLiteral {
    #[serde(rename = "organization.invite.deleted")]
    OrganizationInviteDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationInviteObjectLiteral {
    #[serde(rename = "organization.invite")]
    OrganizationInvite,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationInviteProjectRoleLiteral {
    #[serde(rename = "member")]
    Member,
    #[serde(rename = "owner")]
    Owner,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationInviteRoleLiteral {
    #[serde(rename = "owner")]
    Owner,
    #[serde(rename = "reader")]
    Reader,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationInviteStatusLiteral {
    #[serde(rename = "accepted")]
    Accepted,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "pending")]
    Pending,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationInvitesCreateRequestRoleLiteral {
    #[serde(rename = "reader")]
    Reader,
    #[serde(rename = "owner")]
    Owner,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationDataRetentionObjectLiteral {
    #[serde(rename = "organization.data_retention")]
    OrganizationDataRetention,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationDataRetentionTypeLiteral {
    #[serde(rename = "zero_data_retention")]
    ZeroDataRetention,
    #[serde(rename = "modified_abuse_monitoring")]
    ModifiedAbuseMonitoring,
    #[serde(rename = "enhanced_zero_data_retention")]
    EnhancedZeroDataRetention,
    #[serde(rename = "enhanced_modified_abuse_monitoring")]
    EnhancedModifiedAbuseMonitoring,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendAlertCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendAlertDeletedObjectLiteral {
    #[serde(rename = "organization.spend_alert.deleted")]
    OrganizationSpendAlertDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendAlertIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendAlertNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendAlertObjectLiteral {
    #[serde(rename = "organization.spend_alert")]
    OrganizationSpendAlert,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendLimitDeletedObjectLiteral {
    #[serde(rename = "organization.spend_limit.deleted")]
    OrganizationSpendLimitDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendLimitNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationSpendLimitObjectLiteral {
    #[serde(rename = "organization.spend_limit")]
    OrganizationSpendLimit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationTextWatermarkingObjectLiteral {
    #[serde(rename = "organization.text_watermarking")]
    OrganizationTextWatermarking,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationUserObjectLiteral {
    #[serde(rename = "organization.user")]
    OrganizationUser,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationUserProjectsObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationUserUserObjectLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationWebhookDeletionObjectLiteral {
    #[serde(rename = "webhook_endpoint.deleted")]
    WebhookEndpointDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationWebhookEndpointObjectLiteral {
    #[serde(rename = "webhook_endpoint")]
    WebhookEndpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationWebhookEndpointWithSecretObjectLiteral {
    #[serde(rename = "webhook_endpoint")]
    WebhookEndpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationWebhookEventTypeListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOrganizationWebhookTestResultObjectLiteral {
    #[serde(rename = "webhook_endpoint.test")]
    WebhookEndpointTest,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectAPIKeySpendLimitCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectAPIKeySpendLimitIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectApiKeySpendLimitEnforcementStatusLiteral {
    #[serde(rename = "inactive")]
    Inactive,
    #[serde(rename = "enforcing")]
    Enforcing,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectObjectLiteral {
    #[serde(rename = "organization.project")]
    OrganizationProject,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectResidencyLiteral {
    #[serde(rename = "GLOBAL")]
    GLOBAL,
    #[serde(rename = "US_STORAGE_PROCESSING")]
    USSTORAGEPROCESSING,
    #[serde(rename = "EU_STORAGE_PROCESSING")]
    EUSTORAGEPROCESSING,
    #[serde(rename = "JP_STORAGE")]
    JPSTORAGE,
    #[serde(rename = "JP_STORAGE_PROCESSING")]
    JPSTORAGEPROCESSING,
    #[serde(rename = "KR_STORAGE")]
    KRSTORAGE,
    #[serde(rename = "CA_STORAGE")]
    CASTORAGE,
    #[serde(rename = "SG_STORAGE")]
    SGSTORAGE,
    #[serde(rename = "IN_STORAGE")]
    INSTORAGE,
    #[serde(rename = "IN_STORAGE_PROCESSING")]
    INSTORAGEPROCESSING,
    #[serde(rename = "AU_STORAGE")]
    AUSTORAGE,
    #[serde(rename = "AU_STORAGE_PROCESSING")]
    AUSTORAGEPROCESSING,
    #[serde(rename = "GB_STORAGE")]
    GBSTORAGE,
    #[serde(rename = "AE_STORAGE")]
    AESTORAGE,
    #[serde(rename = "AE_STORAGE_PROCESSING")]
    AESTORAGEPROCESSING,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsAPIKeyDeleteResponseObjectLiteral {
    #[serde(rename = "organization.project.api_key.deleted")]
    OrganizationProjectApiKeyDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsApiKeysListRequestOwnerProjectAccessLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "inactive")]
    Inactive,
    #[serde(rename = "any")]
    Any,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsApiKeysListRequestStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "inactive")]
    Inactive,
    #[serde(rename = "all")]
    All,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsCertificateActivateResponseObjectLiteral {
    #[serde(rename = "organization.project.certificate")]
    OrganizationProjectCertificate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsCertificateDeactivateResponseObjectLiteral {
    #[serde(rename = "organization.project.certificate")]
    OrganizationProjectCertificate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsCertificateListResponseObjectLiteral {
    #[serde(rename = "organization.project.certificate")]
    OrganizationProjectCertificate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsCertificatesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsCreateRequestResidencyLiteral {
    #[serde(rename = "GLOBAL")]
    GLOBAL,
    #[serde(rename = "US_STORAGE_PROCESSING")]
    USSTORAGEPROCESSING,
    #[serde(rename = "EU_STORAGE_PROCESSING")]
    EUSTORAGEPROCESSING,
    #[serde(rename = "JP_STORAGE")]
    JPSTORAGE,
    #[serde(rename = "JP_STORAGE_PROCESSING")]
    JPSTORAGEPROCESSING,
    #[serde(rename = "KR_STORAGE")]
    KRSTORAGE,
    #[serde(rename = "CA_STORAGE")]
    CASTORAGE,
    #[serde(rename = "SG_STORAGE")]
    SGSTORAGE,
    #[serde(rename = "IN_STORAGE")]
    INSTORAGE,
    #[serde(rename = "IN_STORAGE_PROCESSING")]
    INSTORAGEPROCESSING,
    #[serde(rename = "AU_STORAGE")]
    AUSTORAGE,
    #[serde(rename = "AU_STORAGE_PROCESSING")]
    AUSTORAGEPROCESSING,
    #[serde(rename = "GB_STORAGE")]
    GBSTORAGE,
    #[serde(rename = "AE_STORAGE")]
    AESTORAGE,
    #[serde(rename = "AE_STORAGE_PROCESSING")]
    AESTORAGEPROCESSING,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsDataRetentionUpdateRequestRetentionTypeLiteral {
    #[serde(rename = "organization_default")]
    OrganizationDefault,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "zero_data_retention")]
    ZeroDataRetention,
    #[serde(rename = "modified_abuse_monitoring")]
    ModifiedAbuseMonitoring,
    #[serde(rename = "enhanced_zero_data_retention")]
    EnhancedZeroDataRetention,
    #[serde(rename = "enhanced_modified_abuse_monitoring")]
    EnhancedModifiedAbuseMonitoring,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsGroupDeleteResponseObjectLiteral {
    #[serde(rename = "project.group.deleted")]
    ProjectGroupDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsGroupsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsGroupsRetrieveRequestGroupTypeLiteral {
    #[serde(rename = "group")]
    Group,
    #[serde(rename = "tenant_group")]
    TenantGroup,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsGroupsRoleCreateResponseGroupObjectLiteral {
    #[serde(rename = "group")]
    Group,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsGroupsRoleCreateResponseObjectLiteral {
    #[serde(rename = "group.role")]
    GroupRole,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsGroupsRolesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "scale")]
    Scale,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "scale")]
    Scale,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsHealthAlertRulesListRequestTypeLiteral {
    #[serde(rename = "error_rate")]
    ErrorRate,
    #[serde(rename = "prompt_cache_hit_rate")]
    PromptCacheHitRate,
    #[serde(rename = "rate_limit_utilization")]
    RateLimitUtilization,
    #[serde(rename = "service_tier_fallback_rate")]
    ServiceTierFallbackRate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsModelPermissionsUpdateRequestModeLiteral {
    #[serde(rename = "allow_list")]
    AllowList,
    #[serde(rename = "deny_list")]
    DenyList,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectAPIKeyObjectLiteral {
    #[serde(rename = "organization.project.api_key")]
    OrganizationProjectApiKey,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectAPIKeyOwnerProjectAccessLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "inactive")]
    Inactive,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectAPIKeyStatusLiteral {
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "inactive")]
    Inactive,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectApiKeyOwnerTypeLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "service_account")]
    ServiceAccount,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectDataRetentionObjectLiteral {
    #[serde(rename = "project.data_retention")]
    ProjectDataRetention,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectDataRetentionTypeLiteral {
    #[serde(rename = "organization_default")]
    OrganizationDefault,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "zero_data_retention")]
    ZeroDataRetention,
    #[serde(rename = "modified_abuse_monitoring")]
    ModifiedAbuseMonitoring,
    #[serde(rename = "enhanced_zero_data_retention")]
    EnhancedZeroDataRetention,
    #[serde(rename = "enhanced_modified_abuse_monitoring")]
    EnhancedModifiedAbuseMonitoring,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectGroupGroupTypeLiteral {
    #[serde(rename = "group")]
    Group,
    #[serde(rename = "tenant_group")]
    TenantGroup,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectGroupObjectLiteral {
    #[serde(rename = "project.group")]
    ProjectGroup,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectModelPermissionsDeletedObjectLiteral {
    #[serde(rename = "project.model_permissions.deleted")]
    ProjectModelPermissionsDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectModelPermissionsModeLiteral {
    #[serde(rename = "allow_list")]
    AllowList,
    #[serde(rename = "deny_list")]
    DenyList,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectModelPermissionsObjectLiteral {
    #[serde(rename = "project.model_permissions")]
    ProjectModelPermissions,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectRateLimitObjectLiteral {
    #[serde(rename = "project.rate_limit")]
    ProjectRateLimit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectServiceAccountObjectLiteral {
    #[serde(rename = "organization.project.service_account")]
    OrganizationProjectServiceAccount,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectServiceAccountRoleLiteral {
    #[serde(rename = "owner")]
    Owner,
    #[serde(rename = "member")]
    Member,
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectServiceTierSettingsDefaultLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "scale")]
    Scale,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersArm0Literal {
    #[serde(rename = "all")]
    All,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectServiceTierSettingsObjectLiteral {
    #[serde(rename = "project.service_tier_settings")]
    ProjectServiceTierSettings,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendAlertCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendAlertDeletedObjectLiteral {
    #[serde(rename = "project.spend_alert.deleted")]
    ProjectSpendAlertDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendAlertIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendAlertNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendAlertObjectLiteral {
    #[serde(rename = "project.spend_alert")]
    ProjectSpendAlert,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendLimitDeletedObjectLiteral {
    #[serde(rename = "project.spend_limit.deleted")]
    ProjectSpendLimitDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendLimitNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectSpendLimitObjectLiteral {
    #[serde(rename = "project.spend_limit")]
    ProjectSpendLimit,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectTextWatermarkingObjectLiteral {
    #[serde(rename = "project.text_watermarking")]
    ProjectTextWatermarking,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectTextWatermarkingSourceLiteral {
    #[serde(rename = "organization_default")]
    OrganizationDefault,
    #[serde(rename = "project_override")]
    ProjectOverride,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsProjectUserObjectLiteral {
    #[serde(rename = "organization.project.user")]
    OrganizationProjectUser,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsRoleDeleteResponseObjectLiteral {
    #[serde(rename = "role.deleted")]
    RoleDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsRolesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKeyObjectLiteral {
    #[serde(rename = "organization.project.service_account.api_key")]
    OrganizationProjectServiceAccountApiKey,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountCreateResponseObjectLiteral {
    #[serde(rename = "organization.project.service_account")]
    OrganizationProjectServiceAccount,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountCreateResponseRoleLiteral {
    #[serde(rename = "member")]
    Member,
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountDeleteResponseObjectLiteral {
    #[serde(rename = "organization.project.service_account.deleted")]
    OrganizationProjectServiceAccountDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponseObjectLiteral {
    #[serde(rename = "organization.project.service_account.api_key")]
    OrganizationProjectServiceAccountApiKey,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceAccountsUpdateRequestRoleLiteral {
    #[serde(rename = "member")]
    Member,
    #[serde(rename = "owner")]
    Owner,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestDefaultLiteral {
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "scale")]
    Scale,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersArm0Literal {
    #[serde(rename = "all")]
    All,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendAlertsCreateRequestCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendAlertsCreateRequestIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendAlertsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendAlertsUpdateRequestCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendAlertsUpdateRequestIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendLimitUpdateRequestCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsSpendLimitUpdateRequestIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsTextWatermarkingUpdateRequestSourceLiteral {
    #[serde(rename = "organization_default")]
    OrganizationDefault,
    #[serde(rename = "project_override")]
    ProjectOverride,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsUserDeleteResponseObjectLiteral {
    #[serde(rename = "organization.project.user.deleted")]
    OrganizationProjectUserDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsUsersRoleCreateResponseObjectLiteral {
    #[serde(rename = "user.role")]
    UserRole,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationProjectsUsersRolesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationRoleDeleteResponseObjectLiteral {
    #[serde(rename = "role.deleted")]
    RoleDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationRoleObjectLiteral {
    #[serde(rename = "role")]
    Role,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationRolesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendAlertCreateParamsNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendAlertUpdateParamsNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendAlertsCreateRequestCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendAlertsCreateRequestIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendAlertsListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendAlertsUpdateRequestCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendAlertsUpdateRequestIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendLimitUpdateParamsNotificationChannelTypeLiteral {
    #[serde(rename = "email")]
    Email,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendLimitUpdateRequestCurrencyLiteral {
    #[serde(rename = "USD")]
    USD,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationSpendLimitUpdateRequestIntervalLiteral {
    #[serde(rename = "month")]
    Month,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioSpeechesRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioSpeechesRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioSpeechesResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioSpeechesResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioTranscriptionsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioTranscriptionsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioTranscriptionsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageAudioTranscriptionsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCodeInterpreterSessionsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCodeInterpreterSessionsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCodeInterpreterSessionsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCodeInterpreterSessionsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCompletionsRequestApiSourceLiteral {
    #[serde(rename = "agents_api")]
    AgentsApi,
    #[serde(rename = "unlabeled")]
    Unlabeled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCompletionsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCompletionsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
    #[serde(rename = "batch")]
    Batch,
    #[serde(rename = "service_tier")]
    ServiceTier,
    #[serde(rename = "api_source")]
    ApiSource,
    #[serde(rename = "completion_window")]
    CompletionWindow,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCompletionsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCompletionsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCostsRequestApiSourceLiteral {
    #[serde(rename = "agents_api")]
    AgentsApi,
    #[serde(rename = "unlabeled")]
    Unlabeled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCostsRequestBucketWidthLiteral {
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCostsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "line_item")]
    LineItem,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "api_source")]
    ApiSource,
    #[serde(rename = "completion_window")]
    CompletionWindow,
    #[serde(rename = "model_family")]
    ModelFamily,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCostsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageCostsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageDecisionsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageDecisionsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
    #[serde(rename = "batch")]
    Batch,
    #[serde(rename = "service_tier")]
    ServiceTier,
    #[serde(rename = "api_source")]
    ApiSource,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageDecisionsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageDecisionsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageEmbeddingsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageEmbeddingsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageEmbeddingsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageEmbeddingsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageFileSearchCallsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageFileSearchCallsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "vector_store_id")]
    VectorStoreId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageFileSearchCallsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageFileSearchCallsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageImagesRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageImagesRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
    #[serde(rename = "size")]
    Size,
    #[serde(rename = "source")]
    Source,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageImagesRequestSizesItemLiteral {
    #[serde(rename = "256x256")]
    Value256x256,
    #[serde(rename = "512x512")]
    Value512x512,
    #[serde(rename = "1024x1024")]
    Value1024x1024,
    #[serde(rename = "1792x1792")]
    Value1792x1792,
    #[serde(rename = "1024x1792")]
    Value1024x1792,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageImagesRequestSourcesItemLiteral {
    #[serde(rename = "image.generation")]
    ImageGeneration,
    #[serde(rename = "image.edit")]
    ImageEdit,
    #[serde(rename = "image.variation")]
    ImageVariation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageImagesResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageImagesResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageModerationsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageModerationsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageModerationsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageModerationsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageVectorStoresRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageVectorStoresRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageVectorStoresResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageVectorStoresResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageWebSearchCallsRequestBucketWidthLiteral {
    #[serde(rename = "1m")]
    Value1m,
    #[serde(rename = "1h")]
    Value1h,
    #[serde(rename = "1d")]
    Value1d,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageWebSearchCallsRequestContextLevelsItemLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageWebSearchCallsRequestGroupByItemLiteral {
    #[serde(rename = "project_id")]
    ProjectId,
    #[serde(rename = "user_id")]
    UserId,
    #[serde(rename = "api_key_id")]
    ApiKeyId,
    #[serde(rename = "model")]
    Model,
    #[serde(rename = "context_level")]
    ContextLevel,
    #[serde(rename = "api_source")]
    ApiSource,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageWebSearchCallsResponseDataObjectLiteral {
    #[serde(rename = "bucket")]
    Bucket,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsageWebSearchCallsResponseObjectLiteral {
    #[serde(rename = "page")]
    Page,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUserDeleteResponseObjectLiteral {
    #[serde(rename = "organization.user.deleted")]
    OrganizationUserDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsersRoleCreateResponseObjectLiteral {
    #[serde(rename = "user.role")]
    UserRole,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationUsersRolesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWebhooksListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProviderDeletedObjectLiteral {
    #[serde(rename = "organization.workload_identity_provider.deleted")]
    OrganizationWorkloadIdentityProviderDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProviderObjectLiteral {
    #[serde(rename = "organization.workload_identity_provider")]
    OrganizationWorkloadIdentityProvider,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProviderTypeLiteral {
    #[serde(rename = "oidc")]
    Oidc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProvidersCreateRequestTypeLiteral {
    #[serde(rename = "oidc")]
    Oidc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeletedObjectLiteral {
    #[serde(rename = "organization.workload_identity_federation_rule.deleted")]
    OrganizationWorkloadIdentityFederationRuleDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProvidersFederationRuleObjectLiteral {
    #[serde(rename = "organization.workload_identity_federation_rule")]
    OrganizationWorkloadIdentityFederationRule,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationWorkloadIdentityProvidersListRequestOrderLiteral {
    #[serde(rename = "asc")]
    Asc,
    #[serde(rename = "desc")]
    Desc,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeUnion
{
    Alternative1(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm0Literal),
    Alternative2(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeUnion
{
    Alternative1(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm0Literal),
    Alternative2(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeUnion
{
    Alternative1(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm0Literal),
    Alternative2(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeUnion
{
    Alternative1(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm0Literal),
    Alternative2(GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationExternalKeysCreateRequest {
    Aws(Box<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAws>),
    Gcp(Box<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcp>),
    Azure(
        Box<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzure>,
    ),
    Oci(Box<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOci>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationExternalKeysCreateRequestPurposeUnion {
    Alternative1(GenAdminOrganizationExternalKeysCreateRequestPurposeArm0Literal),
    Alternative2(GenAdminOrganizationExternalKeysCreateRequestPurposeArm1Literal),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersUnion {
    Alternative1(GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersArm0Literal),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersUnion {
    Alternative1(
        GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersArm0Literal,
    ),
    Alternative2(Vec<Value>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationUsageCostsRequestModelFamiliesUnion {
    Alternative1(String),
    Alternative2(Vec<String>),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequestAttributeMatchersEntryUnion
{
    Alternative1(String),
    Alternative2(bool),
    Alternative3(i64),
    Alternative4(f64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequestAttributeMatchersEntryUnion
{
    Alternative1(String),
    Alternative2(bool),
    Alternative3(i64),
    Alternative4(f64),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminAPIKey {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    pub object: GenAdminOrganizationAdminAPIKeyObjectLiteral,
    pub owner: Box<GenAdminOrganizationAdminApiKeyOwner>,
    #[serde(rename = "redacted_value")]
    pub redactedValue: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_used_at"
    )]
    pub lastUsedAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminAPIKeyCreateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    pub object: GenAdminOrganizationAdminAPIKeyCreateResponseObjectLiteral,
    pub owner: Value,
    #[serde(rename = "redacted_value")]
    pub redactedValue: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_used_at"
    )]
    pub lastUsedAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub value: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminAPIKeyDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationAdminAPIKeyDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminApiKeyOwner {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub object: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListParamsEffectiveAt {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gt: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gte: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lt: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lte: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponse {
    pub id: String,
    #[serde(rename = "effective_at")]
    pub effectiveAt: i64,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationAuditLogListResponseTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub actor: Optional<Box<GenAdminOrganizationAuditLogListResponseActor>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_key.created"
    )]
    pub apiKeyCreated: Optional<Box<GenAdminOrganizationAuditLogListResponseAPIKeyCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_key.deleted"
    )]
    pub apiKeyDeleted: Optional<Box<GenAdminOrganizationAuditLogListResponseAPIKeyDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_key.updated"
    )]
    pub apiKeyUpdated: Optional<Box<GenAdminOrganizationAuditLogListResponseAPIKeyUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "certificate.created"
    )]
    pub certificateCreated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCertificateCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "certificate.deleted"
    )]
    pub certificateDeleted:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCertificateDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "certificate.updated"
    )]
    pub certificateUpdated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCertificateUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "certificates.activated"
    )]
    pub certificatesActivated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCertificatesActivated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "certificates.deactivated"
    )]
    pub certificatesDeactivated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCertificatesDeactivated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "checkpoint.permission.created"
    )]
    pub checkpointPermissionCreated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "checkpoint.permission.deleted"
    )]
    pub checkpointPermissionDeleted:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCheckpointPermissionDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_key.registered"
    )]
    pub externalKeyRegistered:
        Optional<Box<GenAdminOrganizationAuditLogListResponseExternalKeyRegistered>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_key.removed"
    )]
    pub externalKeyRemoved:
        Optional<Box<GenAdminOrganizationAuditLogListResponseExternalKeyRemoved>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_storage.registered"
    )]
    pub externalStorageRegistered:
        Optional<Box<GenAdminOrganizationAuditLogListResponseExternalStorageRegistered>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_storage.removed"
    )]
    pub externalStorageRemoved:
        Optional<Box<GenAdminOrganizationAuditLogListResponseExternalStorageRemoved>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group.created"
    )]
    pub groupCreated: Optional<Box<GenAdminOrganizationAuditLogListResponseGroupCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group.deleted"
    )]
    pub groupDeleted: Optional<Box<GenAdminOrganizationAuditLogListResponseGroupDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group.updated"
    )]
    pub groupUpdated: Optional<Box<GenAdminOrganizationAuditLogListResponseGroupUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "invite.accepted"
    )]
    pub inviteAccepted: Optional<Box<GenAdminOrganizationAuditLogListResponseInviteAccepted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "invite.deleted"
    )]
    pub inviteDeleted: Optional<Box<GenAdminOrganizationAuditLogListResponseInviteDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "invite.sent"
    )]
    pub inviteSent: Optional<Box<GenAdminOrganizationAuditLogListResponseInviteSent>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ip_allowlist.config.activated"
    )]
    pub ipAllowlistConfigActivated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseIPAllowlistConfigActivated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ip_allowlist.config.deactivated"
    )]
    pub ipAllowlistConfigDeactivated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseIPAllowlistConfigDeactivated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ip_allowlist.created"
    )]
    pub ipAllowlistCreated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseIPAllowlistCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ip_allowlist.deleted"
    )]
    pub ipAllowlistDeleted:
        Optional<Box<GenAdminOrganizationAuditLogListResponseIPAllowlistDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ip_allowlist.updated"
    )]
    pub ipAllowlistUpdated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseIPAllowlistUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "login.failed"
    )]
    pub loginFailed: Optional<Box<GenAdminOrganizationAuditLogListResponseLoginFailed>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "login.succeeded"
    )]
    pub loginSucceeded: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "logout.failed"
    )]
    pub logoutFailed: Optional<Box<GenAdminOrganizationAuditLogListResponseLogoutFailed>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "logout.succeeded"
    )]
    pub logoutSucceeded: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "organization.updated"
    )]
    pub organizationUpdated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseOrganizationUpdated>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub project: Optional<Box<GenAdminOrganizationAuditLogListResponseProject>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project.archived"
    )]
    pub projectArchived: Optional<Box<GenAdminOrganizationAuditLogListResponseProjectArchived>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project.created"
    )]
    pub projectCreated: Optional<Box<GenAdminOrganizationAuditLogListResponseProjectCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project.deleted"
    )]
    pub projectDeleted: Optional<Box<GenAdminOrganizationAuditLogListResponseProjectDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project.updated"
    )]
    pub projectUpdated: Optional<Box<GenAdminOrganizationAuditLogListResponseProjectUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "rate_limit.deleted"
    )]
    pub rateLimitDeleted: Optional<Box<GenAdminOrganizationAuditLogListResponseRateLimitDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "rate_limit.updated"
    )]
    pub rateLimitUpdated: Optional<Box<GenAdminOrganizationAuditLogListResponseRateLimitUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role.assignment.created"
    )]
    pub roleAssignmentCreated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseRoleAssignmentCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role.assignment.deleted"
    )]
    pub roleAssignmentDeleted:
        Optional<Box<GenAdminOrganizationAuditLogListResponseRoleAssignmentDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role.bound_to_resource"
    )]
    pub roleBoundToResource:
        Optional<Box<GenAdminOrganizationAuditLogListResponseRoleBoundToResource>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role.created"
    )]
    pub roleCreated: Optional<Box<GenAdminOrganizationAuditLogListResponseRoleCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role.deleted"
    )]
    pub roleDeleted: Optional<Box<GenAdminOrganizationAuditLogListResponseRoleDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role.unbound_from_resource"
    )]
    pub roleUnboundFromResource:
        Optional<Box<GenAdminOrganizationAuditLogListResponseRoleUnboundFromResource>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role.updated"
    )]
    pub roleUpdated: Optional<Box<GenAdminOrganizationAuditLogListResponseRoleUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "scim.disabled"
    )]
    pub scimDisabled: Optional<Box<GenAdminOrganizationAuditLogListResponseScimDisabled>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "scim.enabled"
    )]
    pub scimEnabled: Optional<Box<GenAdminOrganizationAuditLogListResponseScimEnabled>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_account.created"
    )]
    pub serviceAccountCreated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseServiceAccountCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_account.deleted"
    )]
    pub serviceAccountDeleted:
        Optional<Box<GenAdminOrganizationAuditLogListResponseServiceAccountDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_account.updated"
    )]
    pub serviceAccountUpdated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseServiceAccountUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user.added"
    )]
    pub userAdded: Optional<Box<GenAdminOrganizationAuditLogListResponseUserAdded>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user.deleted"
    )]
    pub userDeleted: Optional<Box<GenAdminOrganizationAuditLogListResponseUserDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user.updated"
    )]
    pub userUpdated: Optional<Box<GenAdminOrganizationAuditLogListResponseUserUpdated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_provider_mapping.created"
    )]
    pub workloadIdentityProviderMappingCreated: Optional<
        Box<GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingCreated>,
    >,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_provider_mapping.deleted"
    )]
    pub workloadIdentityProviderMappingDeleted: Optional<
        Box<GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingDeleted>,
    >,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_provider_mapping.updated"
    )]
    pub workloadIdentityProviderMappingUpdated: Optional<
        Box<GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingUpdated>,
    >,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_provider.created"
    )]
    pub workloadIdentityProviderCreated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderCreated>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_provider.deleted"
    )]
    pub workloadIdentityProviderDeleted:
        Optional<Box<GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderDeleted>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_provider.updated"
    )]
    pub workloadIdentityProviderUpdated:
        Optional<Box<GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderUpdated>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseAPIKeyCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Box<GenAdminOrganizationAuditLogListResponseAPIKeyCreatedData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseAPIKeyCreatedData {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub scopes: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseAPIKeyDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseAPIKeyUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested:
        Optional<Box<GenAdminOrganizationAuditLogListResponseAPIKeyUpdatedChangesRequested>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseAPIKeyUpdatedChangesRequested {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_in_seconds"
    )]
    pub expiresInSeconds: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub scopes: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseActor {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_key"
    )]
    pub apiKey: Optional<Box<GenAdminOrganizationAuditLogListResponseActorAPIKey>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub session: Optional<Box<GenAdminOrganizationAuditLogListResponseActorSession>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenAdminOrganizationAuditLogListResponseActorTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseActorAPIKey {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_account"
    )]
    pub serviceAccount: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenAdminOrganizationAuditLogListResponseActorAPIKeyTypeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseActorSession {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "ip_address"
    )]
    pub ipAddress: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCertificateCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCertificateDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub certificate: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCertificateUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCertificatesActivated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub certificates: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCertificatesDeactivated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub certificates: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data:
        Optional<Box<GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreatedData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreatedData {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "fine_tuned_model_checkpoint"
    )]
    pub fineTunedModelCheckpoint: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_id"
    )]
    pub projectId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseCheckpointPermissionDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseExternalKeyRegistered {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseExternalKeyRemoved {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseExternalStorageRegistered {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Box<GenAdminOrganizationAuditLogListResponseExternalStorageRegisteredData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseExternalStorageRegisteredData {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub geography: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub provider: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseExternalStorageRemoved {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseGroupCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Box<GenAdminOrganizationAuditLogListResponseGroupCreatedData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseGroupCreatedData {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group_name"
    )]
    pub groupName: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseGroupDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseGroupUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested:
        Optional<Box<GenAdminOrganizationAuditLogListResponseGroupUpdatedChangesRequested>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseGroupUpdatedChangesRequested {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group_name"
    )]
    pub groupName: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseIPAllowlistConfigActivated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub configs: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseIPAllowlistConfigDeactivated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub configs: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseIPAllowlistCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_ips"
    )]
    pub allowedIps: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseIPAllowlistDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_ips"
    )]
    pub allowedIps: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseIPAllowlistUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_ips"
    )]
    pub allowedIps: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseInviteAccepted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseInviteDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseInviteSent {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Box<GenAdminOrganizationAuditLogListResponseInviteSentData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseInviteSentData {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseLoginFailed {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "error_code"
    )]
    pub errorCode: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "error_message"
    )]
    pub errorMessage: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseLogoutFailed {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "error_code"
    )]
    pub errorCode: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "error_message"
    )]
    pub errorMessage: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseOrganizationUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested:
        Optional<Box<GenAdminOrganizationAuditLogListResponseOrganizationUpdatedChangesRequested>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseOrganizationUpdatedChangesRequested {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_call_logging"
    )]
    pub apiCallLogging: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_call_logging_project_ids"
    )]
    pub apiCallLoggingProjectIds: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "threads_ui_visibility"
    )]
    pub threadsUiVisibility: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub title: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "usage_dashboard_visibility"
    )]
    pub usageDashboardVisibility: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseProject {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseProjectArchived {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseProjectCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Box<GenAdminOrganizationAuditLogListResponseProjectCreatedData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseProjectCreatedData {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub title: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseProjectDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseProjectUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested:
        Optional<Box<GenAdminOrganizationAuditLogListResponseProjectUpdatedChangesRequested>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseProjectUpdatedChangesRequested {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub title: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRateLimitDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRateLimitUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested:
        Optional<Box<GenAdminOrganizationAuditLogListResponseRateLimitUpdatedChangesRequested>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRateLimitUpdatedChangesRequested {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_1_day_max_input_tokens"
    )]
    pub batch1DayMaxInputTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_audio_megabytes_per_1_minute"
    )]
    pub maxAudioMegabytesPer1Minute: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_images_per_1_minute"
    )]
    pub maxImagesPer1Minute: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_requests_per_1_day"
    )]
    pub maxRequestsPer1Day: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_requests_per_1_minute"
    )]
    pub maxRequestsPer1Minute: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_tokens_per_1_minute"
    )]
    pub maxTokensPer1Minute: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleAssignmentCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "principal_id"
    )]
    pub principalId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "principal_type"
    )]
    pub principalType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_id"
    )]
    pub resourceId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_type"
    )]
    pub resourceType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleAssignmentDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "principal_id"
    )]
    pub principalId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "principal_type"
    )]
    pub principalType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_id"
    )]
    pub resourceId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_type"
    )]
    pub resourceType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleBoundToResource {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_id"
    )]
    pub connectorId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_name"
    )]
    pub connectorName: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub permissions: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_id"
    )]
    pub resourceId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_type"
    )]
    pub resourceType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_id"
    )]
    pub roleId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub source: Optional<GenAdminOrganizationAuditLogListResponseRoleBoundToResourceSourceLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workspace_id"
    )]
    pub workspaceId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub permissions: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_id"
    )]
    pub resourceId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_type"
    )]
    pub resourceType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_name"
    )]
    pub roleName: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleUnboundFromResource {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_id"
    )]
    pub connectorId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "connector_name"
    )]
    pub connectorName: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub permissions: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_id"
    )]
    pub resourceId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_type"
    )]
    pub resourceType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_id"
    )]
    pub roleId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub source:
        Optional<GenAdminOrganizationAuditLogListResponseRoleUnboundFromResourceSourceLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workspace_id"
    )]
    pub workspaceId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested:
        Optional<Box<GenAdminOrganizationAuditLogListResponseRoleUpdatedChangesRequested>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseRoleUpdatedChangesRequested {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "permissions_added"
    )]
    pub permissionsAdded: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "permissions_removed"
    )]
    pub permissionsRemoved: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_id"
    )]
    pub resourceId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "resource_type"
    )]
    pub resourceType: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_name"
    )]
    pub roleName: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseScimDisabled {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseScimEnabled {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseServiceAccountCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Box<GenAdminOrganizationAuditLogListResponseServiceAccountCreatedData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseServiceAccountCreatedData {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseServiceAccountDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseServiceAccountUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested: Optional<
        Box<GenAdminOrganizationAuditLogListResponseServiceAccountUpdatedChangesRequested>,
    >,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseServiceAccountUpdatedChangesRequested {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseUserAdded {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Box<GenAdminOrganizationAuditLogListResponseUserAddedData>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseUserAddedData {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseUserDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseUserUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested:
        Optional<Box<GenAdminOrganizationAuditLogListResponseUserUpdatedChangesRequested>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseUserUpdatedChangesRequested {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingCreated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "identity_provider_id"
    )]
    pub identityProviderId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingDeleted {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "identity_provider_id"
    )]
    pub identityProviderId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_id"
    )]
    pub projectId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_account_id"
    )]
    pub serviceAccountId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "identity_provider_id"
    )]
    pub identityProviderId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderUpdated {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "changes_requested"
    )]
    pub changesRequested: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificate {
    pub id: String,
    #[serde(rename = "certificate_details")]
    pub certificateDetails: Box<GenAdminOrganizationCertificateCertificateDetails>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationCertificateObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub active: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateActivateResponse {
    pub id: String,
    pub active: bool,
    #[serde(rename = "certificate_details")]
    pub certificateDetails: Box<GenAdminOrganizationCertificateActivateResponseCertificateDetails>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationCertificateActivateResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateActivateResponseCertificateDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_at"
    )]
    pub validAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateCertificateDetails {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub content: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_at"
    )]
    pub validAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateDeactivateResponse {
    pub id: String,
    pub active: bool,
    #[serde(rename = "certificate_details")]
    pub certificateDetails:
        Box<GenAdminOrganizationCertificateDeactivateResponseCertificateDetails>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationCertificateDeactivateResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateDeactivateResponseCertificateDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_at"
    )]
    pub validAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateDeleteResponse {
    pub id: String,
    pub object: GenAdminOrganizationCertificateDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateListResponse {
    pub id: String,
    pub active: bool,
    #[serde(rename = "certificate_details")]
    pub certificateDetails: Box<GenAdminOrganizationCertificateListResponseCertificateDetails>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationCertificateListResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificateListResponseCertificateDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_at"
    )]
    pub validAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalKey {
    pub id: String,
    #[serde(rename = "api_project_ids")]
    pub apiProjectIds: Vec<String>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: String,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(rename = "workspace_id")]
    pub workspaceId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audience: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_id"
    )]
    pub externalId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "key_name"
    )]
    pub keyName: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "key_ocid"
    )]
    pub keyOcid: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "key_version"
    )]
    pub keyVersion: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "key_version_ocid"
    )]
    pub keyVersionOcid: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "kms_arn"
    )]
    pub kmsArn: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "kms_key_location"
    )]
    pub kmsKeyLocation: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "kms_key_name"
    )]
    pub kmsKeyName: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "kms_key_ring_name"
    )]
    pub kmsKeyRingName: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "kms_key_version"
    )]
    pub kmsKeyVersion: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "kms_project_id"
    )]
    pub kmsProjectId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub purpose: Optional<GenAdminOrganizationExternalKeyPurposeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub region: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_arn"
    )]
    pub roleArn: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tenant_id"
    )]
    pub tenantId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vault_ocid"
    )]
    pub vaultOcid: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "vault_uri"
    )]
    pub vaultUri: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_pool_id"
    )]
    pub workloadIdentityPoolId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_project_number"
    )]
    pub workloadIdentityProjectNumber: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "workload_identity_provider_id"
    )]
    pub workloadIdentityProviderId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAws {
    #[serde(rename = "external_id")]
    pub externalId: String,
    #[serde(rename = "kms_arn")]
    pub kmsArn: String,
    pub name: String,
    #[serde(rename = "role_arn")]
    pub roleArn: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeUnion>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzure {
    #[serde(rename = "key_name")]
    pub keyName: String,
    pub name: String,
    #[serde(rename = "tenant_id")]
    pub tenantId: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzureTypeLiteral,
    #[serde(rename = "vault_uri")]
    pub vaultUri: String,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "key_version")]
    pub keyVersion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeUnion>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcp {
    pub audience: String,
    #[serde(rename = "kms_key_location")]
    pub kmsKeyLocation: String,
    #[serde(rename = "kms_key_name")]
    pub kmsKeyName: String,
    #[serde(rename = "kms_key_ring_name")]
    pub kmsKeyRingName: String,
    #[serde(rename = "kms_project_id")]
    pub kmsProjectId: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpTypeLiteral,
    #[serde(rename = "workload_identity_pool_id")]
    pub workloadIdentityPoolId: String,
    #[serde(rename = "workload_identity_project_number")]
    pub workloadIdentityProjectNumber: String,
    #[serde(rename = "workload_identity_provider_id")]
    pub workloadIdentityProviderId: String,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "kms_key_version")]
    pub kmsKeyVersion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeUnion>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOci {
    #[serde(rename = "key_ocid")]
    pub keyOcid: String,
    pub name: String,
    pub region: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciTypeLiteral,
    #[serde(rename = "vault_ocid")]
    pub vaultOcid: String,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "key_version_ocid")]
    pub keyVersionOcid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeUnion>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalKeyValidateResponse {
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalStorageConfiguration {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub geography: String,
    pub object: GenAdminOrganizationExternalStorageConfigurationObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    pub provider: Value,
    pub status: GenAdminOrganizationExternalStorageConfigurationStatusLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalStorageDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationExternalStorageDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroup {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "group_type")]
    pub groupType: GenAdminOrganizationGroupGroupTypeLiteral,
    #[serde(rename = "is_scim_managed")]
    pub isScimManaged: bool,
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationGroupDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupUpdateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "is_scim_managed")]
    pub isScimManaged: bool,
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsOrganizationGroupUser {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub email: Optional<String>,
    pub name: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRoleCreateResponse {
    pub group: Box<GenAdminOrganizationGroupsRoleCreateResponseGroup>,
    pub object: GenAdminOrganizationGroupsRoleCreateResponseObjectLiteral,
    pub role: Box<GenAdminOrganizationRole>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRoleCreateResponseGroup {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenAdminOrganizationGroupsRoleCreateResponseGroupObjectLiteral,
    #[serde(rename = "scim_managed")]
    pub scimManaged: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRoleDeleteResponse {
    pub deleted: bool,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRoleListResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationGroupsRoleListResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationGroupsRoleListResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRoleRetrieveResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationGroupsRoleRetrieveResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationGroupsRoleRetrieveResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUserCreateResponse {
    #[serde(rename = "group_id")]
    pub groupId: String,
    pub object: GenAdminOrganizationGroupsUserCreateResponseObjectLiteral,
    #[serde(rename = "user_id")]
    pub userId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUserDeleteResponse {
    pub deleted: bool,
    pub object: GenAdminOrganizationGroupsUserDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUserRetrieveResponse {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub email: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "is_service_account"
    )]
    pub isServiceAccount: Optional<bool>,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub picture: Optional<String>,
    #[serde(rename = "user_type")]
    pub userType: GenAdminOrganizationGroupsUserRetrieveResponseUserTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleCreateParamsFilters {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub models: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "observability_tags"
    )]
    pub observabilityTags: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_ids"
    )]
    pub projectIds: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tiers"
    )]
    pub serviceTiers: Optional<
        Vec<GenAdminOrganizationHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral>,
    >,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleCreateParamsNotifications {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<Box<GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsEmail>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<Box<GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsWebhook>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsEmail {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "org_owners"
    )]
    pub orgOwners: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_owners"
    )]
    pub projectOwners: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsWebhook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleUpdateParamsFilters {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub models: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "observability_tags"
    )]
    pub observabilityTags: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_ids"
    )]
    pub projectIds: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tiers"
    )]
    pub serviceTiers: Optional<
        Vec<GenAdminOrganizationHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral>,
    >,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleUpdateParamsNotifications {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<Box<GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsEmail>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook: Option<Box<GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsWebhook>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsEmail {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "org_owners"
    )]
    pub orgOwners: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_owners"
    )]
    pub projectOwners: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsWebhook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthDeletedHealthAlertRule {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationHealthDeletedHealthAlertRuleObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlert {
    pub id: String,
    #[serde(rename = "alert_rule_id")]
    pub alertRuleId: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub dimensions: Box<GenAdminOrganizationHealthHealthAlertDimensions>,
    pub measurement: Value,
    pub object: GenAdminOrganizationHealthHealthAlertObjectLiteral,
    #[serde(rename = "occurred_at")]
    pub occurredAt: i64,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationHealthHealthAlertTypeLiteral,
    pub window: Box<GenAdminOrganizationHealthHealthAlertWindow>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group_by"
    )]
    pub groupBy: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlertDimensions {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_id"
    )]
    pub projectId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "http_status"
    )]
    pub httpStatus: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "observability_tag"
    )]
    pub observabilityTag: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlertRule {
    pub id: String,
    pub condition: Value,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub enabled: bool,
    pub filters: Box<GenAdminOrganizationHealthHealthAlertRuleFilters>,
    pub name: String,
    pub notifications: Box<GenAdminOrganizationHealthHealthAlertRuleNotifications>,
    pub object: GenAdminOrganizationHealthHealthAlertRuleObjectLiteral,
    #[serde(rename = "organization_id")]
    pub organizationId: String,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    pub version: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlertRuleFilters {
    pub models: Vec<String>,
    #[serde(rename = "observability_tags")]
    pub observabilityTags: Vec<String>,
    #[serde(rename = "project_ids")]
    pub projectIds: Vec<String>,
    #[serde(rename = "service_tiers")]
    pub serviceTiers: Vec<GenAdminOrganizationHealthHealthAlertRuleFiltersServiceTiersItemLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlertRuleNotifications {
    pub email: Box<GenAdminOrganizationHealthHealthAlertRuleNotificationsEmail>,
    pub webhook: Box<GenAdminOrganizationHealthHealthAlertRuleNotificationsWebhook>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlertRuleNotificationsEmail {
    pub addresses: Vec<String>,
    pub enabled: bool,
    #[serde(rename = "org_owners")]
    pub orgOwners: bool,
    #[serde(rename = "project_owners")]
    pub projectOwners: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlertRuleNotificationsWebhook {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthHealthAlertWindow {
    #[serde(rename = "ended_at")]
    pub endedAt: i64,
    #[serde(rename = "started_at")]
    pub startedAt: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationInvite {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub email: String,
    pub object: GenAdminOrganizationInviteObjectLiteral,
    pub projects: Vec<Box<GenAdminOrganizationInviteProject>>,
    pub role: GenAdminOrganizationInviteRoleLiteral,
    pub status: GenAdminOrganizationInviteStatusLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "accepted_at"
    )]
    pub acceptedAt: Optional<i64>,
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
pub struct GenAdminOrganizationInviteCreateParamsProject {
    pub id: String,
    pub role: GenAdminOrganizationInviteCreateParamsProjectRoleLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationInviteDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationInviteDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationInviteProject {
    pub id: String,
    pub role: GenAdminOrganizationInviteProjectRoleLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationDataRetention {
    pub object: GenAdminOrganizationOrganizationDataRetentionObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationOrganizationDataRetentionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationSpendAlert {
    pub id: String,
    pub currency: GenAdminOrganizationOrganizationSpendAlertCurrencyLiteral,
    pub interval: GenAdminOrganizationOrganizationSpendAlertIntervalLiteral,
    #[serde(rename = "notification_channel")]
    pub notificationChannel: Box<GenAdminOrganizationOrganizationSpendAlertNotificationChannel>,
    pub object: GenAdminOrganizationOrganizationSpendAlertObjectLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationSpendAlertDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationOrganizationSpendAlertDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationSpendAlertNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationOrganizationSpendAlertNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationSpendLimit {
    pub currency: String,
    pub enforcement: Box<GenAdminOrganizationOrganizationSpendLimitEnforcement>,
    pub interval: String,
    pub object: GenAdminOrganizationOrganizationSpendLimitObjectLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "notification_channel"
    )]
    pub notificationChannel:
        Optional<Box<GenAdminOrganizationOrganizationSpendLimitNotificationChannel>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationSpendLimitDeleted {
    pub deleted: bool,
    pub object: GenAdminOrganizationOrganizationSpendLimitDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationSpendLimitEnforcement {
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationSpendLimitNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationOrganizationSpendLimitNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationTextWatermarking {
    #[serde(rename = "enabled_model_ids")]
    pub enabledModelIds: Vec<String>,
    pub object: GenAdminOrganizationOrganizationTextWatermarkingObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationUser {
    pub id: String,
    #[serde(rename = "added_at")]
    pub addedAt: i64,
    pub object: GenAdminOrganizationOrganizationUserObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_key_last_used_at"
    )]
    pub apiKeyLastUsedAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub created: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "developer_persona"
    )]
    pub developerPersona: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub email: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "is_default"
    )]
    pub isDefault: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "is_scale_tier_authorized_purchaser"
    )]
    pub isScaleTierAuthorizedPurchaser: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "is_scim_managed"
    )]
    pub isScimManaged: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "is_service_account"
    )]
    pub isServiceAccount: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub projects: Optional<Box<GenAdminOrganizationOrganizationUserProjects>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "technical_level"
    )]
    pub technicalLevel: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<Box<GenAdminOrganizationOrganizationUserUser>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationUserProjects {
    pub data: Vec<Value>,
    pub object: GenAdminOrganizationOrganizationUserProjectsObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationUserUser {
    pub id: String,
    pub object: GenAdminOrganizationOrganizationUserUserObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub banned: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "banned_at"
    )]
    pub bannedAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub picture: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationWebhookDeletion {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationOrganizationWebhookDeletionObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationWebhookEndpoint {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "event_types")]
    pub eventTypes: Vec<String>,
    pub name: String,
    pub object: GenAdminOrganizationOrganizationWebhookEndpointObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "signing_secret_hint"
    )]
    pub signingSecretHint: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "updated_at"
    )]
    pub updatedAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationWebhookEndpointWithSecret {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "event_types")]
    pub eventTypes: Vec<String>,
    pub name: String,
    pub object: GenAdminOrganizationOrganizationWebhookEndpointWithSecretObjectLiteral,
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
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "updated_at"
    )]
    pub updatedAt: Optional<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationWebhookEventTypeList {
    pub data: Vec<String>,
    pub object: GenAdminOrganizationOrganizationWebhookEventTypeListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOrganizationWebhookTestResult {
    #[serde(rename = "event_type")]
    pub eventType: String,
    pub object: GenAdminOrganizationOrganizationWebhookTestResultObjectLiteral,
    #[serde(rename = "status_code")]
    pub statusCode: i64,
    pub success: bool,
    #[serde(rename = "webhook_endpoint_id")]
    pub webhookEndpointId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProject {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenAdminOrganizationProjectObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "archived_at"
    )]
    pub archivedAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_key_id"
    )]
    pub externalKeyId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub residency: Optional<GenAdminOrganizationProjectResidencyLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectAPIKeySpendLimit {
    pub currency: GenAdminOrganizationProjectAPIKeySpendLimitCurrencyLiteral,
    pub enforcement: Box<GenAdminOrganizationProjectApiKeySpendLimitEnforcement>,
    pub interval: GenAdminOrganizationProjectAPIKeySpendLimitIntervalLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectApiKeySpendLimitEnforcement {
    pub status: GenAdminOrganizationProjectApiKeySpendLimitEnforcementStatusLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsAPIKeyDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsAPIKeyDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimit {
    pub currency: GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitCurrencyLiteral,
    pub interval: GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitIntervalLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificateActivateResponse {
    pub id: String,
    pub active: bool,
    #[serde(rename = "certificate_details")]
    pub certificateDetails:
        Box<GenAdminOrganizationProjectsCertificateActivateResponseCertificateDetails>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationProjectsCertificateActivateResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificateActivateResponseCertificateDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_at"
    )]
    pub validAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificateDeactivateResponse {
    pub id: String,
    pub active: bool,
    #[serde(rename = "certificate_details")]
    pub certificateDetails:
        Box<GenAdminOrganizationProjectsCertificateDeactivateResponseCertificateDetails>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationProjectsCertificateDeactivateResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificateDeactivateResponseCertificateDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_at"
    )]
    pub validAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificateListResponse {
    pub id: String,
    pub active: bool,
    #[serde(rename = "certificate_details")]
    pub certificateDetails:
        Box<GenAdminOrganizationProjectsCertificateListResponseCertificateDetails>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationProjectsCertificateListResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificateListResponseCertificateDetails {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_at"
    )]
    pub validAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupDeleteResponse {
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsGroupDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRoleCreateResponse {
    pub group: Box<GenAdminOrganizationProjectsGroupsRoleCreateResponseGroup>,
    pub object: GenAdminOrganizationProjectsGroupsRoleCreateResponseObjectLiteral,
    pub role: Box<GenAdminOrganizationRole>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRoleCreateResponseGroup {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenAdminOrganizationProjectsGroupsRoleCreateResponseGroupObjectLiteral,
    #[serde(rename = "scim_managed")]
    pub scimManaged: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRoleDeleteResponse {
    pub deleted: bool,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRoleListResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationProjectsGroupsRoleListResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationProjectsGroupsRoleListResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRoleRetrieveResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationProjectsGroupsRoleRetrieveResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationProjectsGroupsRoleRetrieveResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFilters {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub models: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "observability_tags"
    )]
    pub observabilityTags: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_ids"
    )]
    pub projectIds: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tiers"
    )]
    pub serviceTiers: Optional<
        Vec<GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral>,
    >,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotifications {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email:
        Option<Box<GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsEmail>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook:
        Option<Box<GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsWebhook>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsEmail {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "org_owners"
    )]
    pub orgOwners: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_owners"
    )]
    pub projectOwners: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsWebhook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFilters {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub models: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "observability_tags"
    )]
    pub observabilityTags: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_ids"
    )]
    pub projectIds: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tiers"
    )]
    pub serviceTiers: Optional<
        Vec<GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral>,
    >,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotifications {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email:
        Option<Box<GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsEmail>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub webhook:
        Option<Box<GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsWebhook>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsEmail {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub addresses: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "org_owners"
    )]
    pub orgOwners: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_owners"
    )]
    pub projectOwners: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsWebhook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsCodeInterpreter {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsFileSearch {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsImageGeneration {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsMcp {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsWebSearch {
    pub enabled: bool,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectAPIKey {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_used_at"
    )]
    pub lastUsedAt: Optional<i64>,
    pub name: String,
    pub object: GenAdminOrganizationProjectsProjectAPIKeyObjectLiteral,
    pub owner: Box<GenAdminOrganizationProjectsProjectApiKeyOwner>,
    #[serde(rename = "owner_project_access")]
    pub ownerProjectAccess: GenAdminOrganizationProjectsProjectAPIKeyOwnerProjectAccessLiteral,
    #[serde(rename = "redacted_value")]
    pub redactedValue: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "deleted_at"
    )]
    pub deletedAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_limit"
    )]
    pub spendLimit: Optional<Box<GenAdminOrganizationProjectAPIKeySpendLimit>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenAdminOrganizationProjectsProjectAPIKeyStatusLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectApiKeyOwner {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_account"
    )]
    pub serviceAccount: Optional<Box<GenAdminOrganizationProjectsProjectApiKeyOwnerServiceAccount>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenAdminOrganizationProjectsProjectApiKeyOwnerTypeLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub user: Optional<Box<GenAdminOrganizationProjectsProjectApiKeyOwnerUser>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectApiKeyOwnerServiceAccount {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub role: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectApiKeyOwnerUser {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub email: String,
    pub name: String,
    pub role: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectDataRetention {
    pub object: GenAdminOrganizationProjectsProjectDataRetentionObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationProjectsProjectDataRetentionTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectGroup {
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "group_id")]
    pub groupId: String,
    #[serde(rename = "group_name")]
    pub groupName: String,
    #[serde(rename = "group_type")]
    pub groupType: GenAdminOrganizationProjectsProjectGroupGroupTypeLiteral,
    pub object: GenAdminOrganizationProjectsProjectGroupObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectHostedToolPermissions {
    #[serde(rename = "code_interpreter")]
    pub codeInterpreter:
        Box<GenAdminOrganizationProjectsProjectHostedToolPermissionsCodeInterpreter>,
    #[serde(rename = "file_search")]
    pub fileSearch: Box<GenAdminOrganizationProjectsProjectHostedToolPermissionsFileSearch>,
    #[serde(rename = "image_generation")]
    pub imageGeneration:
        Box<GenAdminOrganizationProjectsProjectHostedToolPermissionsImageGeneration>,
    pub mcp: Box<GenAdminOrganizationProjectsProjectHostedToolPermissionsMcp>,
    #[serde(rename = "web_search")]
    pub webSearch: Box<GenAdminOrganizationProjectsProjectHostedToolPermissionsWebSearch>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectHostedToolPermissionsCodeInterpreter {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectHostedToolPermissionsFileSearch {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectHostedToolPermissionsImageGeneration {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectHostedToolPermissionsMcp {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectHostedToolPermissionsWebSearch {
    pub enabled: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectModelPermissions {
    pub mode: GenAdminOrganizationProjectsProjectModelPermissionsModeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "model_ids")]
    pub apiModelIds: Option<Vec<String>>,
    pub object: GenAdminOrganizationProjectsProjectModelPermissionsObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectModelPermissionsDeleted {
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsProjectModelPermissionsDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectRateLimit {
    pub id: String,
    #[serde(rename = "max_requests_per_1_minute")]
    pub maxRequestsPer1Minute: i64,
    #[serde(rename = "max_tokens_per_1_minute")]
    pub maxTokensPer1Minute: i64,
    pub model: String,
    pub object: GenAdminOrganizationProjectsProjectRateLimitObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_1_day_max_input_tokens"
    )]
    pub batch1DayMaxInputTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_audio_megabytes_per_1_minute"
    )]
    pub maxAudioMegabytesPer1Minute: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_images_per_1_minute"
    )]
    pub maxImagesPer1Minute: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_requests_per_1_day"
    )]
    pub maxRequestsPer1Day: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectServiceAccount {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenAdminOrganizationProjectsProjectServiceAccountObjectLiteral,
    pub role: GenAdminOrganizationProjectsProjectServiceAccountRoleLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectServiceTierSettings {
    pub default: GenAdminOrganizationProjectsProjectServiceTierSettingsDefaultLiteral,
    #[serde(rename = "enabled_tiers")]
    pub enabledTiers: GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersUnion,
    pub object: GenAdminOrganizationProjectsProjectServiceTierSettingsObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectSpendAlert {
    pub id: String,
    pub currency: GenAdminOrganizationProjectsProjectSpendAlertCurrencyLiteral,
    pub interval: GenAdminOrganizationProjectsProjectSpendAlertIntervalLiteral,
    #[serde(rename = "notification_channel")]
    pub notificationChannel: Box<GenAdminOrganizationProjectsProjectSpendAlertNotificationChannel>,
    pub object: GenAdminOrganizationProjectsProjectSpendAlertObjectLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectSpendAlertDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsProjectSpendAlertDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectSpendAlertNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationProjectsProjectSpendAlertNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectSpendLimit {
    pub currency: String,
    pub enforcement: Box<GenAdminOrganizationProjectsProjectSpendLimitEnforcement>,
    pub interval: String,
    pub object: GenAdminOrganizationProjectsProjectSpendLimitObjectLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "notification_channel"
    )]
    pub notificationChannel:
        Optional<Box<GenAdminOrganizationProjectsProjectSpendLimitNotificationChannel>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectSpendLimitDeleted {
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsProjectSpendLimitDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectSpendLimitEnforcement {
    pub status: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectSpendLimitNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationProjectsProjectSpendLimitNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectTextWatermarking {
    #[serde(rename = "enabled_model_ids")]
    pub enabledModelIds: Vec<String>,
    pub object: GenAdminOrganizationProjectsProjectTextWatermarkingObjectLiteral,
    pub source: GenAdminOrganizationProjectsProjectTextWatermarkingSourceLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsProjectUser {
    pub id: String,
    #[serde(rename = "added_at")]
    pub addedAt: i64,
    pub object: GenAdminOrganizationProjectsProjectUserObjectLiteral,
    pub role: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub email: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRoleDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsRoleDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimit {
    pub currency: GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitCurrencyLiteral,
    pub interval: GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitIntervalLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountCreateResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_key"
    )]
    pub apiKey: Optional<Box<GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKey>>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenAdminOrganizationProjectsServiceAccountCreateResponseObjectLiteral,
    pub role: GenAdminOrganizationProjectsServiceAccountCreateResponseRoleLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKey {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKeyObjectLiteral,
    pub value: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_limit"
    )]
    pub spendLimit: Optional<Box<GenAdminOrganizationProjectAPIKeySpendLimit>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsServiceAccountDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponseObjectLiteral,
    pub value: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_at"
    )]
    pub expiresAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_limit"
    )]
    pub spendLimit: Optional<Box<GenAdminOrganizationProjectAPIKeySpendLimit>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimit {
    pub currency:
        GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitCurrencyLiteral,
    pub interval:
        GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitIntervalLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannel {
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannelTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUserDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationProjectsUserDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRoleCreateResponse {
    pub object: GenAdminOrganizationProjectsUsersRoleCreateResponseObjectLiteral,
    pub role: Box<GenAdminOrganizationRole>,
    pub user: Box<GenAdminOrganizationOrganizationUser>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRoleDeleteResponse {
    pub deleted: bool,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRoleListResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationProjectsUsersRoleListResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationProjectsUsersRoleListResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRoleRetrieveResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationProjectsUsersRoleRetrieveResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationProjectsUsersRoleRetrieveResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationRole {
    pub id: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    pub name: String,
    pub object: GenAdminOrganizationRoleObjectLiteral,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationRoleDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationRoleDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendAlertCreateParamsNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationSpendAlertCreateParamsNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendAlertUpdateParamsNotificationChannel {
    pub recipients: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationSpendAlertUpdateParamsNotificationChannelTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendLimitUpdateParamsNotificationChannel {
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationSpendLimitUpdateParamsNotificationChannelTypeLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "subject_prefix"
    )]
    pub subjectPrefix: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageAudioSpeechesResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageAudioSpeechesResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageAudioSpeechesResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageAudioSpeechesResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageAudioSpeechesResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageAudioTranscriptionsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageAudioTranscriptionsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageAudioTranscriptionsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageAudioTranscriptionsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageAudioTranscriptionsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCodeInterpreterSessionsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageCodeInterpreterSessionsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageCodeInterpreterSessionsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCodeInterpreterSessionsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageCodeInterpreterSessionsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCompletionsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageCompletionsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageCompletionsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCompletionsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageCompletionsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCostsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageCostsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageCostsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCostsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageCostsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageDecisionsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageDecisionsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageDecisionsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageDecisionsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageDecisionsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageEmbeddingsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageEmbeddingsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageEmbeddingsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageEmbeddingsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageEmbeddingsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageFileSearchCallsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageFileSearchCallsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageFileSearchCallsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageFileSearchCallsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageFileSearchCallsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageImagesResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageImagesResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageImagesResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageImagesResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageImagesResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageModerationsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageModerationsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageModerationsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageModerationsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageModerationsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageVectorStoresResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageVectorStoresResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageVectorStoresResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageVectorStoresResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageVectorStoresResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageWebSearchCallsResponse {
    pub data: Vec<Box<GenAdminOrganizationUsageWebSearchCallsResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "next_page"
    )]
    pub nextPage: Optional<String>,
    pub object: GenAdminOrganizationUsageWebSearchCallsResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageWebSearchCallsResponseData {
    #[serde(rename = "end_time")]
    pub endTime: i64,
    pub object: GenAdminOrganizationUsageWebSearchCallsResponseDataObjectLiteral,
    pub results: Vec<Value>,
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUserDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationUserDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRoleCreateResponse {
    pub object: GenAdminOrganizationUsersRoleCreateResponseObjectLiteral,
    pub role: Box<GenAdminOrganizationRole>,
    pub user: Box<GenAdminOrganizationOrganizationUser>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRoleDeleteResponse {
    pub deleted: bool,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRoleListResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationUsersRoleListResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationUsersRoleListResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRoleRetrieveResponse {
    pub id: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "assignment_sources"
    )]
    pub assignmentSources:
        Optional<Vec<Box<GenAdminOrganizationUsersRoleRetrieveResponseAssignmentSource>>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_at"
    )]
    pub createdAt: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by"
    )]
    pub createdBy: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_by_user_obj"
    )]
    pub createdByUserObj: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, Value>>,
    pub name: String,
    pub permissions: Vec<String>,
    #[serde(rename = "predefined_role")]
    pub predefinedRole: bool,
    #[serde(rename = "resource_type")]
    pub resourceType: String,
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
pub struct GenAdminOrganizationUsersRoleRetrieveResponseAssignmentSource {
    #[serde(rename = "principal_id")]
    pub principalId: String,
    #[serde(rename = "principal_type")]
    pub principalType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvider {
    pub id: String,
    #[serde(rename = "attribute_transformations")]
    pub attributeTransformations:
        Vec<Box<GenAdminOrganizationWorkloadIdentityProviderAttributeTransformation>>,
    pub audience: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    pub enabled: bool,
    pub issuer: String,
    pub name: String,
    pub object: GenAdminOrganizationWorkloadIdentityProviderObjectLiteral,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationWorkloadIdentityProviderTypeLiteral,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    pub verification: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProviderAttributeTransformation {
    pub attribute: String,
    pub expression: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProviderCreateParamsAttributeTransformation {
    pub attribute: String,
    pub expression: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProviderDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationWorkloadIdentityProviderDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProviderUpdateParamsAttributeTransformation {
    pub attribute: String,
    pub expression: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRule {
    pub id: String,
    #[serde(rename = "attribute_matchers")]
    pub attributeMatchers: BTreeMap<String, Value>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    pub object: GenAdminOrganizationWorkloadIdentityProvidersFederationRuleObjectLiteral,
    pub permissions: Value,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(rename = "service_account_id")]
    pub serviceAccountId: String,
    #[serde(rename = "updated_at")]
    pub updatedAt: i64,
    #[serde(rename = "workload_identity_provider_id")]
    pub workloadIdentityProviderId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminApiKeysCreateRequest {
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_in_seconds"
    )]
    pub expiresInSeconds: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminApiKeysDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminApiKeysListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub after: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationAdminApiKeysListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAdminApiKeysRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAuditLogsListRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "actor_emails"
    )]
    pub actorEmails: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "actor_ids")]
    pub actorIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "effective_at"
    )]
    pub effectiveAt: Option<Box<GenAdminOrganizationAuditLogListParamsEffectiveAt>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "event_types"
    )]
    pub eventTypes: Option<Vec<GenAdminOrganizationAuditLogsListRequestEventTypesItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "resource_ids"
    )]
    pub resourceIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "tenant_only"
    )]
    pub tenantOnly: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificatesActivateRequest {
    #[serde(rename = "certificate_ids")]
    pub certificateIds: Vec<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificatesCreateRequest {
    pub certificate: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificatesDeactivateRequest {
    #[serde(rename = "certificate_ids")]
    pub certificateIds: Vec<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificatesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificatesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationCertificatesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificatesRetrieveRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<GenAdminOrganizationCertificatesRetrieveRequestIncludeItemLiteral>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCertificatesUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationDataRetentionRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationDataRetentionUpdateRequest {
    #[serde(rename = "retention_type")]
    pub retentionType: GenAdminOrganizationDataRetentionUpdateRequestRetentionTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalKeysDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalKeysListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub after: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationExternalKeysListRequestOrderLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<GenAdminOrganizationExternalKeysListRequestPurposeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalKeysRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalKeysValidateRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalStorageCreateRequest {
    #[serde(rename = "project_id")]
    pub projectId: String,
    pub provider: Value,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalStorageDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalStorageListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub after: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationExternalStorageListRequestOrderLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_id"
    )]
    pub projectId: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalStorageRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationExternalStorageValidateRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsCreateRequest {
    pub name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationGroupsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRolesCreateRequest {
    #[serde(rename = "role_id")]
    pub roleId: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRolesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRolesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationGroupsRolesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsRolesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUpdateRequest {
    pub name: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUsersCreateRequest {
    #[serde(rename = "user_id")]
    pub userId: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUsersDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUsersListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationGroupsUsersListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGroupsUsersRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRulesCreateRequest {
    pub condition: Value,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Box<GenAdminOrganizationHealthAlertRuleCreateParamsFilters>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub notifications: Optional<Box<GenAdminOrganizationHealthAlertRuleCreateParamsNotifications>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRulesDeleteRequest {
    #[serde(rename = "expected_version")]
    pub expectedVersion: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRulesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub wireType: Option<GenAdminOrganizationHealthAlertRulesListRequestTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRulesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertRulesUpdateRequest {
    #[serde(rename = "expected_version")]
    pub expectedVersion: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<Box<GenAdminOrganizationHealthAlertRuleUpdateParamsFilters>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notifications: Option<Box<GenAdminOrganizationHealthAlertRuleUpdateParamsNotifications>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationHealthAlertsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationInvitesCreateRequest {
    pub email: String,
    pub role: GenAdminOrganizationInvitesCreateRequestRoleLiteral,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub projects: Option<Vec<Box<GenAdminOrganizationInviteCreateParamsProject>>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationInvitesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationInvitesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationInvitesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsApiKeysDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsApiKeysListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "owner_project_access"
    )]
    pub ownerProjectAccess:
        Option<GenAdminOrganizationProjectsApiKeysListRequestOwnerProjectAccessLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<GenAdminOrganizationProjectsApiKeysListRequestStatusLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsApiKeysRetrieveRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_disabled"
    )]
    pub includeDisabled: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsApiKeysUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "expires_in_seconds"
    )]
    pub expiresInSeconds: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_limit"
    )]
    pub spendLimit: Optional<Box<GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimit>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsArchiveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificatesActivateRequest {
    #[serde(rename = "certificate_ids")]
    pub certificateIds: Vec<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificatesDeactivateRequest {
    #[serde(rename = "certificate_ids")]
    pub certificateIds: Vec<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCertificatesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationProjectsCertificatesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsCreateRequest {
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_key_id"
    )]
    pub externalKeyId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub geography: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub residency: Optional<GenAdminOrganizationProjectsCreateRequestResidencyLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsDataRetentionRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsDataRetentionUpdateRequest {
    #[serde(rename = "retention_type")]
    pub retentionType: GenAdminOrganizationProjectsDataRetentionUpdateRequestRetentionTypeLiteral,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsCreateRequest {
    #[serde(rename = "group_id")]
    pub groupId: String,
    pub role: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationProjectsGroupsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRetrieveRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "group_type"
    )]
    pub groupType: Option<GenAdminOrganizationProjectsGroupsRetrieveRequestGroupTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRolesCreateRequest {
    #[serde(rename = "role_id")]
    pub roleId: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRolesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRolesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationProjectsGroupsRolesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsGroupsRolesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRulesCreateRequest {
    pub condition: Value,
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub filters: Optional<Box<GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFilters>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub notifications:
        Optional<Box<GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotifications>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest {
    #[serde(rename = "expected_version")]
    pub expectedVersion: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRulesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "type")]
    pub wireType: Option<GenAdminOrganizationProjectsHealthAlertRulesListRequestTypeLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRulesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest {
    #[serde(rename = "expected_version")]
    pub expectedVersion: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filters: Option<Box<GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFilters>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notifications:
        Option<Box<GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotifications>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHealthAlertsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHostedToolPermissionsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "code_interpreter"
    )]
    pub codeInterpreter:
        Optional<Box<GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsCodeInterpreter>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "file_search"
    )]
    pub fileSearch:
        Optional<Box<GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsFileSearch>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_generation"
    )]
    pub imageGeneration:
        Optional<Box<GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsImageGeneration>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mcp: Optional<Box<GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsMcp>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "web_search"
    )]
    pub webSearch:
        Optional<Box<GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsWebSearch>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "include_archived"
    )]
    pub includeArchived: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsModelPermissionsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsModelPermissionsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsModelPermissionsUpdateRequest {
    pub mode: GenAdminOrganizationProjectsModelPermissionsUpdateRequestModeLiteral,
    #[serde(rename = "model_ids")]
    pub modelIds: Vec<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "batch_1_day_max_input_tokens"
    )]
    pub batch1DayMaxInputTokens: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_audio_megabytes_per_1_minute"
    )]
    pub maxAudioMegabytesPer1Minute: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_images_per_1_minute"
    )]
    pub maxImagesPer1Minute: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_requests_per_1_day"
    )]
    pub maxRequestsPer1Day: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_requests_per_1_minute"
    )]
    pub maxRequestsPer1Minute: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "max_tokens_per_1_minute"
    )]
    pub maxTokensPer1Minute: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRolesCreateRequest {
    pub permissions: Vec<String>,
    #[serde(rename = "role_name")]
    pub roleName: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRolesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRolesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationProjectsRolesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRolesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsRolesUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub permissions: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_name"
    )]
    pub roleName: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_in_seconds"
    )]
    pub expiresInSeconds: Optional<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_limit"
    )]
    pub spendLimit:
        Optional<Box<GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimit>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsCreateRequest {
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "create_service_account_only"
    )]
    pub createServiceAccountOnly: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "expires_in_seconds"
    )]
    pub expiresInSeconds: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "spend_limit"
    )]
    pub spendLimit: Optional<Box<GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimit>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceAccountsUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<GenAdminOrganizationProjectsServiceAccountsUpdateRequestRoleLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceTierSettingsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestDefaultLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "enabled_tiers"
    )]
    pub enabledTiers:
        Option<GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersUnion>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendAlertsCreateRequest {
    pub currency: GenAdminOrganizationProjectsSpendAlertsCreateRequestCurrencyLiteral,
    pub interval: GenAdminOrganizationProjectsSpendAlertsCreateRequestIntervalLiteral,
    #[serde(rename = "notification_channel")]
    pub notificationChannel:
        Box<GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannel>,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendAlertsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendAlertsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationProjectsSpendAlertsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendAlertsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendAlertsUpdateRequest {
    pub currency: GenAdminOrganizationProjectsSpendAlertsUpdateRequestCurrencyLiteral,
    pub interval: GenAdminOrganizationProjectsSpendAlertsUpdateRequestIntervalLiteral,
    #[serde(rename = "notification_channel")]
    pub notificationChannel:
        Box<GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannel>,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendLimitDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendLimitRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsSpendLimitUpdateRequest {
    pub currency: GenAdminOrganizationProjectsSpendLimitUpdateRequestCurrencyLiteral,
    pub interval: GenAdminOrganizationProjectsSpendLimitUpdateRequestIntervalLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "notification_channel"
    )]
    pub notificationChannel:
        Optional<Box<GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannel>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsTextWatermarkingRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsTextWatermarkingUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "enabled_model_ids"
    )]
    pub enabledModelIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<GenAdminOrganizationProjectsTextWatermarkingUpdateRequestSourceLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "external_key_id"
    )]
    pub externalKeyId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub geography: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersCreateRequest {
    pub role: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub email: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_id"
    )]
    pub userId: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRolesCreateRequest {
    #[serde(rename = "role_id")]
    pub roleId: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRolesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRolesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationProjectsUsersRolesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersRolesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationProjectsUsersUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationRolesCreateRequest {
    pub permissions: Vec<String>,
    #[serde(rename = "role_name")]
    pub roleName: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationRolesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationRolesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationRolesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationRolesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationRolesUpdateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub permissions: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_name"
    )]
    pub roleName: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendAlertsCreateRequest {
    pub currency: GenAdminOrganizationSpendAlertsCreateRequestCurrencyLiteral,
    pub interval: GenAdminOrganizationSpendAlertsCreateRequestIntervalLiteral,
    #[serde(rename = "notification_channel")]
    pub notificationChannel: Box<GenAdminOrganizationSpendAlertCreateParamsNotificationChannel>,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendAlertsDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendAlertsListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationSpendAlertsListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendAlertsRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendAlertsUpdateRequest {
    pub currency: GenAdminOrganizationSpendAlertsUpdateRequestCurrencyLiteral,
    pub interval: GenAdminOrganizationSpendAlertsUpdateRequestIntervalLiteral,
    #[serde(rename = "notification_channel")]
    pub notificationChannel: Box<GenAdminOrganizationSpendAlertUpdateParamsNotificationChannel>,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendLimitDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendLimitRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationSpendLimitUpdateRequest {
    pub currency: GenAdminOrganizationSpendLimitUpdateRequestCurrencyLiteral,
    pub interval: GenAdminOrganizationSpendLimitUpdateRequestIntervalLiteral,
    #[serde(rename = "threshold_amount")]
    pub thresholdAmount: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "notification_channel"
    )]
    pub notificationChannel:
        Optional<Box<GenAdminOrganizationSpendLimitUpdateParamsNotificationChannel>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationTextWatermarkingRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationTextWatermarkingUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "enabled_model_ids"
    )]
    pub enabledModelIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageAudioSpeechesRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageAudioSpeechesRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageAudioSpeechesRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageAudioTranscriptionsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageAudioTranscriptionsRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageAudioTranscriptionsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCodeInterpreterSessionsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth:
        Option<GenAdminOrganizationUsageCodeInterpreterSessionsRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy:
        Option<Vec<GenAdminOrganizationUsageCodeInterpreterSessionsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCompletionsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_source"
    )]
    pub apiSource: Option<GenAdminOrganizationUsageCompletionsRequestApiSourceLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub batch: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageCompletionsRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageCompletionsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageCostsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_source"
    )]
    pub apiSource: Option<GenAdminOrganizationUsageCostsRequestApiSourceLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageCostsRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageCostsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "line_items"
    )]
    pub lineItems: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "model_families"
    )]
    pub modelFamilies: Option<GenAdminOrganizationUsageCostsRequestModelFamiliesUnion>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageDecisionsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub batch: Optional<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "bucket_width"
    )]
    pub bucketWidth: Optional<GenAdminOrganizationUsageDecisionsRequestBucketWidthLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "end_time"
    )]
    pub endTime: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "group_by"
    )]
    pub groupBy: Optional<Vec<GenAdminOrganizationUsageDecisionsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub models: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub page: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "project_ids"
    )]
    pub projectIds: Optional<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "user_ids"
    )]
    pub userIds: Optional<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageEmbeddingsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageEmbeddingsRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageEmbeddingsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageFileSearchCallsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageFileSearchCallsRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageFileSearchCallsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "vector_store_ids"
    )]
    pub vectorStoreIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageImagesRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageImagesRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageImagesRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sizes: Option<Vec<GenAdminOrganizationUsageImagesRequestSizesItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sources: Option<Vec<GenAdminOrganizationUsageImagesRequestSourcesItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageModerationsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageModerationsRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageModerationsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageVectorStoresRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageVectorStoresRequestBucketWidthLiteral>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageVectorStoresRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsageWebSearchCallsRequest {
    #[serde(rename = "start_time")]
    pub startTime: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "api_key_ids"
    )]
    pub apiKeyIds: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "bucket_width"
    )]
    pub bucketWidth: Option<GenAdminOrganizationUsageWebSearchCallsRequestBucketWidthLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "context_levels"
    )]
    pub contextLevels:
        Option<Vec<GenAdminOrganizationUsageWebSearchCallsRequestContextLevelsItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "end_time")]
    pub endTime: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "group_by")]
    pub groupBy: Option<Vec<GenAdminOrganizationUsageWebSearchCallsRequestGroupByItemLiteral>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub models: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "project_ids"
    )]
    pub projectIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "user_ids")]
    pub userIds: Option<Vec<String>>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emails: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRolesCreateRequest {
    #[serde(rename = "role_id")]
    pub roleId: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRolesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRolesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationUsersRolesListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersRolesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationUsersUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "developer_persona"
    )]
    pub developerPersona: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub role: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "role_id"
    )]
    pub roleId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "technical_level"
    )]
    pub technicalLevel: Optional<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksCreateRequest {
    #[serde(rename = "event_types")]
    pub eventTypes: Vec<String>,
    pub name: String,
    pub url: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksEventTypesListRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksListRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub after: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationWebhooksListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksRotateSecretRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "keep_old_secret_active_for_24_hours"
    )]
    pub keepOldSecretActiveFor24Hours: Option<bool>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksTestRequest {
    #[serde(rename = "event_type")]
    pub eventType: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWebhooksUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "event_types"
    )]
    pub eventTypes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersCreateRequest {
    pub audience: String,
    pub issuer: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationWorkloadIdentityProvidersCreateRequestTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "attribute_transformations"
    )]
    pub attributeTransformations: Option<
        Vec<Box<GenAdminOrganizationWorkloadIdentityProviderCreateParamsAttributeTransformation>>,
    >,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest {
    #[serde(rename = "attribute_matchers")]
    pub attributeMatchers: BTreeMap<String,GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequestAttributeMatchersEntryUnion>,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(rename = "service_account_id")]
    pub serviceAccountId: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRulesDeleteRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order:
        Option<GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequestOrderLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "service_account_id"
    )]
    pub serviceAccountId: Option<String>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRulesRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "attribute_matchers")]
    pub attributeMatchers: Option<BTreeMap<String,GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequestAttributeMatchersEntryUnion>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permissions: Option<Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersListRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<GenAdminOrganizationWorkloadIdentityProvidersListRequestOrderLiteral>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersRetrieveRequest {}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "attribute_transformations"
    )]
    pub attributeTransformations: Option<
        Vec<Box<GenAdminOrganizationWorkloadIdentityProviderUpdateParamsAttributeTransformation>>,
    >,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audience: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issuer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verification: Option<Value>,
}

pub struct GenAdminResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationAdminApiKeysResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationAuditLogsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationCertificatesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationDataRetentionResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationExternalKeysResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationExternalStorageResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationGroupsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationGroupsRolesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationGroupsUsersResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationHealthResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationHealthAlertRulesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationHealthAlertsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationInvitesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsApiKeysResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsCertificatesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsDataRetentionResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsGroupsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsGroupsRolesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsHealthResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsHealthAlertRulesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsHealthAlertsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsHostedToolPermissionsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsModelPermissionsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsRateLimitsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsRolesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsServiceAccountsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsServiceAccountsApiKeysResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsServiceTierSettingsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsSpendAlertsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsSpendLimitResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsTextWatermarkingResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsUsersResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationProjectsUsersRolesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationRolesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationSpendAlertsResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationSpendLimitResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationTextWatermarkingResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationUsageResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationUsersResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationUsersRolesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationWebhooksResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationWebhooksEventTypesResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationWorkloadIdentityProvidersResource<'a> {
    client: &'a Client,
}
pub struct GenAdminOrganizationWorkloadIdentityProvidersFederationRulesResource<'a> {
    client: &'a Client,
}
impl Client {
    pub fn Admin(&self) -> GenAdminResource<'_> {
        GenAdminResource { client: self }
    }
}

impl<'a> GenAdminResource<'a> {
    pub fn Organization(&self) -> GenAdminOrganizationResource<'a> {
        GenAdminOrganizationResource {
            client: self.client,
        }
    }
}

impl<'a> GenAdminOrganizationResource<'a> {
    pub fn AdminApiKeys(&self) -> GenAdminOrganizationAdminApiKeysResource<'a> {
        GenAdminOrganizationAdminApiKeysResource {
            client: self.client,
        }
    }
    pub fn AuditLogs(&self) -> GenAdminOrganizationAuditLogsResource<'a> {
        GenAdminOrganizationAuditLogsResource {
            client: self.client,
        }
    }
    pub fn Certificates(&self) -> GenAdminOrganizationCertificatesResource<'a> {
        GenAdminOrganizationCertificatesResource {
            client: self.client,
        }
    }
    pub fn DataRetention(&self) -> GenAdminOrganizationDataRetentionResource<'a> {
        GenAdminOrganizationDataRetentionResource {
            client: self.client,
        }
    }
    pub fn ExternalKeys(&self) -> GenAdminOrganizationExternalKeysResource<'a> {
        GenAdminOrganizationExternalKeysResource {
            client: self.client,
        }
    }
    pub fn ExternalStorage(&self) -> GenAdminOrganizationExternalStorageResource<'a> {
        GenAdminOrganizationExternalStorageResource {
            client: self.client,
        }
    }
    pub fn Groups(&self) -> GenAdminOrganizationGroupsResource<'a> {
        GenAdminOrganizationGroupsResource {
            client: self.client,
        }
    }
    pub fn Health(&self) -> GenAdminOrganizationHealthResource<'a> {
        GenAdminOrganizationHealthResource {
            client: self.client,
        }
    }
    pub fn Invites(&self) -> GenAdminOrganizationInvitesResource<'a> {
        GenAdminOrganizationInvitesResource {
            client: self.client,
        }
    }
    pub fn Projects(&self) -> GenAdminOrganizationProjectsResource<'a> {
        GenAdminOrganizationProjectsResource {
            client: self.client,
        }
    }
    pub fn Roles(&self) -> GenAdminOrganizationRolesResource<'a> {
        GenAdminOrganizationRolesResource {
            client: self.client,
        }
    }
    pub fn SpendAlerts(&self) -> GenAdminOrganizationSpendAlertsResource<'a> {
        GenAdminOrganizationSpendAlertsResource {
            client: self.client,
        }
    }
    pub fn SpendLimit(&self) -> GenAdminOrganizationSpendLimitResource<'a> {
        GenAdminOrganizationSpendLimitResource {
            client: self.client,
        }
    }
    pub fn TextWatermarking(&self) -> GenAdminOrganizationTextWatermarkingResource<'a> {
        GenAdminOrganizationTextWatermarkingResource {
            client: self.client,
        }
    }
    pub fn Usage(&self) -> GenAdminOrganizationUsageResource<'a> {
        GenAdminOrganizationUsageResource {
            client: self.client,
        }
    }
    pub fn Users(&self) -> GenAdminOrganizationUsersResource<'a> {
        GenAdminOrganizationUsersResource {
            client: self.client,
        }
    }
    pub fn Webhooks(&self) -> GenAdminOrganizationWebhooksResource<'a> {
        GenAdminOrganizationWebhooksResource {
            client: self.client,
        }
    }
    pub fn WorkloadIdentityProviders(
        &self,
    ) -> GenAdminOrganizationWorkloadIdentityProvidersResource<'a> {
        GenAdminOrganizationWorkloadIdentityProvidersResource {
            client: self.client,
        }
    }
}

impl<'a> GenAdminOrganizationAdminApiKeysResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationAdminApiKeysCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationAdminAPIKeyCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/admin_api_keys",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["name", "expires_in_seconds"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationAdminApiKeysCreateRequest,
    ) -> Result<GenAdminOrganizationAdminAPIKeyCreateResponse, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        keyId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationAdminAPIKeyDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/admin_api_keys/{key_id}",
                pathArgs: &[("key_id", keyId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        keyId: &str,
    ) -> Result<GenAdminOrganizationAdminAPIKeyDeleteResponse, Error> {
        self.PrepareDelete(keyId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationAdminApiKeysListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationAdminAPIKey, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/admin_api_keys",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationAdminApiKeysListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationAdminAPIKey, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        keyId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationAdminAPIKey>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/admin_api_keys/{key_id}",
                pathArgs: &[("key_id", keyId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(&self, keyId: &str) -> Result<GenAdminOrganizationAdminAPIKey, Error> {
        self.PrepareRetrieve(keyId)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationAuditLogsResource<'a> {
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationAuditLogsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationAuditLogListResponse, true>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/audit_logs",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "actor_emails",
                    "actor_ids",
                    "after",
                    "before",
                    "effective_at",
                    "event_types",
                    "limit",
                    "project_ids",
                    "resource_ids",
                    "tenant_only",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationAuditLogsListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationAuditLogListResponse, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationCertificatesResource<'a> {
    pub fn PrepareActivate(
        &self,
        params: &GenAdminOrganizationCertificatesActivateRequest,
    ) -> Result<IndexedRequest<IndexedList<GenAdminOrganizationCertificateActivateResponse>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/certificates/activate",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["certificate_ids"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Activate(
        &self,
        params: &GenAdminOrganizationCertificatesActivateRequest,
    ) -> Result<IndexedList<GenAdminOrganizationCertificateActivateResponse>, Error> {
        self.PrepareActivate(params)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationCertificatesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationCertificate>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/certificates",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["certificate", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationCertificatesCreateRequest,
    ) -> Result<GenAdminOrganizationCertificate, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDeactivate(
        &self,
        params: &GenAdminOrganizationCertificatesDeactivateRequest,
    ) -> Result<IndexedRequest<IndexedList<GenAdminOrganizationCertificateDeactivateResponse>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/certificates/deactivate",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["certificate_ids"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Deactivate(
        &self,
        params: &GenAdminOrganizationCertificatesDeactivateRequest,
    ) -> Result<IndexedList<GenAdminOrganizationCertificateDeactivateResponse>, Error> {
        self.PrepareDeactivate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        certificateId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationCertificateDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/certificates/{certificate_id}",
                pathArgs: &[("certificate_id", certificateId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        certificateId: &str,
    ) -> Result<GenAdminOrganizationCertificateDeleteResponse, Error> {
        self.PrepareDelete(certificateId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationCertificatesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationCertificateListResponse, true>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/certificates",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationCertificatesListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationCertificateListResponse, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        certificateId: &str,
        params: &GenAdminOrganizationCertificatesRetrieveRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationCertificate>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/certificates/{certificate_id}",
                pathArgs: &[("certificate_id", certificateId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["include"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        certificateId: &str,
        params: &GenAdminOrganizationCertificatesRetrieveRequest,
    ) -> Result<GenAdminOrganizationCertificate, Error> {
        self.PrepareRetrieve(certificateId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        certificateId: &str,
        params: &GenAdminOrganizationCertificatesUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationCertificate>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/certificates/{certificate_id}",
                pathArgs: &[("certificate_id", certificateId)],
                fixedQuery: &[],
                bodyKeys: &["name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        certificateId: &str,
        params: &GenAdminOrganizationCertificatesUpdateRequest,
    ) -> Result<GenAdminOrganizationCertificate, Error> {
        self.PrepareUpdate(certificateId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationDataRetentionResource<'a> {
    pub fn PrepareRetrieve(
        &self,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationDataRetention>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/data_retention",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(&self) -> Result<GenAdminOrganizationOrganizationDataRetention, Error> {
        self.PrepareRetrieve()?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        params: &GenAdminOrganizationDataRetentionUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationDataRetention>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/data_retention",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["retention_type"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        params: &GenAdminOrganizationDataRetentionUpdateRequest,
    ) -> Result<GenAdminOrganizationOrganizationDataRetention, Error> {
        self.PrepareUpdate(params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationExternalKeysResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationExternalKeysCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalKey>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/external_keys",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "external_id",
                    "kms_arn",
                    "name",
                    "role_arn",
                    "type",
                    "purpose",
                    "audience",
                    "kms_key_location",
                    "kms_key_name",
                    "kms_key_ring_name",
                    "kms_project_id",
                    "workload_identity_pool_id",
                    "workload_identity_project_number",
                    "workload_identity_provider_id",
                    "kms_key_version",
                    "key_name",
                    "tenant_id",
                    "vault_uri",
                    "key_version",
                    "key_ocid",
                    "region",
                    "vault_ocid",
                    "key_version_ocid",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationExternalKeysCreateRequest,
    ) -> Result<GenAdminOrganizationExternalKey, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        externalKeyId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalKey>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/external_keys/{external_key_id}",
                pathArgs: &[("external_key_id", externalKeyId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        externalKeyId: &str,
    ) -> Result<GenAdminOrganizationExternalKey, Error> {
        self.PrepareDelete(externalKeyId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationExternalKeysListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationExternalKey, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/external_keys",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order", "purpose"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationExternalKeysListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationExternalKey, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        externalKeyId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalKey>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/external_keys/{external_key_id}",
                pathArgs: &[("external_key_id", externalKeyId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        externalKeyId: &str,
    ) -> Result<GenAdminOrganizationExternalKey, Error> {
        self.PrepareRetrieve(externalKeyId)?.Send(self.client).await
    }
    pub fn PrepareValidate(
        &self,
        externalKeyId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalKeyValidateResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/external_keys/{external_key_id}/validate",
                pathArgs: &[("external_key_id", externalKeyId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Validate(
        &self,
        externalKeyId: &str,
    ) -> Result<GenAdminOrganizationExternalKeyValidateResponse, Error> {
        self.PrepareValidate(externalKeyId)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationExternalStorageResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationExternalStorageCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalStorageConfiguration>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/external_storage",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["project_id", "provider"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationExternalStorageCreateRequest,
    ) -> Result<GenAdminOrganizationExternalStorageConfiguration, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        externalStorageId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalStorageDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/external_storage/{external_storage_id}",
                pathArgs: &[("external_storage_id", externalStorageId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        externalStorageId: &str,
    ) -> Result<GenAdminOrganizationExternalStorageDeleted, Error> {
        self.PrepareDelete(externalStorageId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationExternalStorageListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenAdminOrganizationExternalStorageConfiguration, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/external_storage",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order", "project_id"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationExternalStorageListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationExternalStorageConfiguration, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        externalStorageId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalStorageConfiguration>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/external_storage/{external_storage_id}",
                pathArgs: &[("external_storage_id", externalStorageId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        externalStorageId: &str,
    ) -> Result<GenAdminOrganizationExternalStorageConfiguration, Error> {
        self.PrepareRetrieve(externalStorageId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareValidate(
        &self,
        externalStorageId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationExternalStorageConfiguration>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/external_storage/{external_storage_id}/validate",
                pathArgs: &[("external_storage_id", externalStorageId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Validate(
        &self,
        externalStorageId: &str,
    ) -> Result<GenAdminOrganizationExternalStorageConfiguration, Error> {
        self.PrepareValidate(externalStorageId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationGroupsResource<'a> {
    pub fn Roles(&self) -> GenAdminOrganizationGroupsRolesResource<'a> {
        GenAdminOrganizationGroupsRolesResource {
            client: self.client,
        }
    }
    pub fn Users(&self) -> GenAdminOrganizationGroupsUsersResource<'a> {
        GenAdminOrganizationGroupsUsersResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationGroupsCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroup>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/groups",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationGroupsCreateRequest,
    ) -> Result<GenAdminOrganizationGroup, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        groupId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/groups/{group_id}",
                pathArgs: &[("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        groupId: &str,
    ) -> Result<GenAdminOrganizationGroupDeleteResponse, Error> {
        self.PrepareDelete(groupId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationGroupsListRequest,
    ) -> Result<IndexedRequest<IndexedNextPage<GenAdminOrganizationGroup, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/groups",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationGroupsListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationGroup, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        groupId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroup>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/groups/{group_id}",
                pathArgs: &[("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(&self, groupId: &str) -> Result<GenAdminOrganizationGroup, Error> {
        self.PrepareRetrieve(groupId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupUpdateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/groups/{group_id}",
                pathArgs: &[("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &["name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsUpdateRequest,
    ) -> Result<GenAdminOrganizationGroupUpdateResponse, Error> {
        self.PrepareUpdate(groupId, params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationGroupsRolesResource<'a> {
    pub fn PrepareCreate(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsRolesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupsRoleCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/groups/{group_id}/roles",
                pathArgs: &[("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &["role_id"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsRolesCreateRequest,
    ) -> Result<GenAdminOrganizationGroupsRoleCreateResponse, Error> {
        self.PrepareCreate(groupId, params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        groupId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupsRoleDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/groups/{group_id}/roles/{role_id}",
                pathArgs: &[("group_id", groupId), ("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        groupId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationGroupsRoleDeleteResponse, Error> {
        self.PrepareDelete(groupId, roleId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsRolesListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationGroupsRoleListResponse, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/groups/{group_id}/roles",
                pathArgs: &[("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsRolesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationGroupsRoleListResponse, false>, Error> {
        self.PrepareList(groupId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        groupId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupsRoleRetrieveResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/groups/{group_id}/roles/{role_id}",
                pathArgs: &[("group_id", groupId), ("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        groupId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationGroupsRoleRetrieveResponse, Error> {
        self.PrepareRetrieve(groupId, roleId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationGroupsUsersResource<'a> {
    pub fn PrepareCreate(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsUsersCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupsUserCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/groups/{group_id}/users",
                pathArgs: &[("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &["user_id"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsUsersCreateRequest,
    ) -> Result<GenAdminOrganizationGroupsUserCreateResponse, Error> {
        self.PrepareCreate(groupId, params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        groupId: &str,
        userId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupsUserDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/groups/{group_id}/users/{user_id}",
                pathArgs: &[("group_id", groupId), ("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        groupId: &str,
        userId: &str,
    ) -> Result<GenAdminOrganizationGroupsUserDeleteResponse, Error> {
        self.PrepareDelete(groupId, userId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsUsersListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationGroupsOrganizationGroupUser, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/groups/{group_id}/users",
                pathArgs: &[("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        groupId: &str,
        params: &GenAdminOrganizationGroupsUsersListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationGroupsOrganizationGroupUser, false>, Error>
    {
        self.PrepareList(groupId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        groupId: &str,
        userId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationGroupsUserRetrieveResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/groups/{group_id}/users/{user_id}",
                pathArgs: &[("group_id", groupId), ("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        groupId: &str,
        userId: &str,
    ) -> Result<GenAdminOrganizationGroupsUserRetrieveResponse, Error> {
        self.PrepareRetrieve(groupId, userId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationHealthResource<'a> {
    pub fn AlertRules(&self) -> GenAdminOrganizationHealthAlertRulesResource<'a> {
        GenAdminOrganizationHealthAlertRulesResource {
            client: self.client,
        }
    }
    pub fn Alerts(&self) -> GenAdminOrganizationHealthAlertsResource<'a> {
        GenAdminOrganizationHealthAlertsResource {
            client: self.client,
        }
    }
}

impl<'a> GenAdminOrganizationHealthAlertRulesResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationHealthAlertRulesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlertRule>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/health/alert_rules",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["condition", "name", "enabled", "filters", "notifications"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationHealthAlertRulesCreateRequest,
    ) -> Result<GenAdminOrganizationHealthHealthAlertRule, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        alertRuleId: &str,
        params: &GenAdminOrganizationHealthAlertRulesDeleteRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthDeletedHealthAlertRule>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/health/alert_rules/{alert_rule_id}",
                pathArgs: &[("alert_rule_id", alertRuleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["expected_version"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        alertRuleId: &str,
        params: &GenAdminOrganizationHealthAlertRulesDeleteRequest,
    ) -> Result<GenAdminOrganizationHealthDeletedHealthAlertRule, Error> {
        self.PrepareDelete(alertRuleId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationHealthAlertRulesListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationHealthHealthAlertRule, true>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/health/alert_rules",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["enabled", "limit", "page", "type"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationHealthAlertRulesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationHealthHealthAlertRule, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        alertRuleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlertRule>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/health/alert_rules/{alert_rule_id}",
                pathArgs: &[("alert_rule_id", alertRuleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        alertRuleId: &str,
    ) -> Result<GenAdminOrganizationHealthHealthAlertRule, Error> {
        self.PrepareRetrieve(alertRuleId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        alertRuleId: &str,
        params: &GenAdminOrganizationHealthAlertRulesUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlertRule>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/health/alert_rules/{alert_rule_id}",
                pathArgs: &[("alert_rule_id", alertRuleId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "expected_version",
                    "condition",
                    "enabled",
                    "filters",
                    "name",
                    "notifications",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        alertRuleId: &str,
        params: &GenAdminOrganizationHealthAlertRulesUpdateRequest,
    ) -> Result<GenAdminOrganizationHealthHealthAlertRule, Error> {
        self.PrepareUpdate(alertRuleId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationHealthAlertsResource<'a> {
    pub fn PrepareRetrieve(
        &self,
        alertId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlert>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/health/alerts/{alert_id}",
                pathArgs: &[("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        alertId: &str,
    ) -> Result<GenAdminOrganizationHealthHealthAlert, Error> {
        self.PrepareRetrieve(alertId)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationInvitesResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationInvitesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationInvite>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/invites",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["email", "role", "projects"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationInvitesCreateRequest,
    ) -> Result<GenAdminOrganizationInvite, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        inviteId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationInviteDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/invites/{invite_id}",
                pathArgs: &[("invite_id", inviteId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        inviteId: &str,
    ) -> Result<GenAdminOrganizationInviteDeleteResponse, Error> {
        self.PrepareDelete(inviteId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationInvitesListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationInvite, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/invites",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationInvitesListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationInvite, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        inviteId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationInvite>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/invites/{invite_id}",
                pathArgs: &[("invite_id", inviteId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(&self, inviteId: &str) -> Result<GenAdminOrganizationInvite, Error> {
        self.PrepareRetrieve(inviteId)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationProjectsResource<'a> {
    pub fn ApiKeys(&self) -> GenAdminOrganizationProjectsApiKeysResource<'a> {
        GenAdminOrganizationProjectsApiKeysResource {
            client: self.client,
        }
    }
    pub fn Certificates(&self) -> GenAdminOrganizationProjectsCertificatesResource<'a> {
        GenAdminOrganizationProjectsCertificatesResource {
            client: self.client,
        }
    }
    pub fn DataRetention(&self) -> GenAdminOrganizationProjectsDataRetentionResource<'a> {
        GenAdminOrganizationProjectsDataRetentionResource {
            client: self.client,
        }
    }
    pub fn Groups(&self) -> GenAdminOrganizationProjectsGroupsResource<'a> {
        GenAdminOrganizationProjectsGroupsResource {
            client: self.client,
        }
    }
    pub fn Health(&self) -> GenAdminOrganizationProjectsHealthResource<'a> {
        GenAdminOrganizationProjectsHealthResource {
            client: self.client,
        }
    }
    pub fn HostedToolPermissions(
        &self,
    ) -> GenAdminOrganizationProjectsHostedToolPermissionsResource<'a> {
        GenAdminOrganizationProjectsHostedToolPermissionsResource {
            client: self.client,
        }
    }
    pub fn ModelPermissions(&self) -> GenAdminOrganizationProjectsModelPermissionsResource<'a> {
        GenAdminOrganizationProjectsModelPermissionsResource {
            client: self.client,
        }
    }
    pub fn RateLimits(&self) -> GenAdminOrganizationProjectsRateLimitsResource<'a> {
        GenAdminOrganizationProjectsRateLimitsResource {
            client: self.client,
        }
    }
    pub fn Roles(&self) -> GenAdminOrganizationProjectsRolesResource<'a> {
        GenAdminOrganizationProjectsRolesResource {
            client: self.client,
        }
    }
    pub fn ServiceAccounts(&self) -> GenAdminOrganizationProjectsServiceAccountsResource<'a> {
        GenAdminOrganizationProjectsServiceAccountsResource {
            client: self.client,
        }
    }
    pub fn ServiceTierSettings(
        &self,
    ) -> GenAdminOrganizationProjectsServiceTierSettingsResource<'a> {
        GenAdminOrganizationProjectsServiceTierSettingsResource {
            client: self.client,
        }
    }
    pub fn SpendAlerts(&self) -> GenAdminOrganizationProjectsSpendAlertsResource<'a> {
        GenAdminOrganizationProjectsSpendAlertsResource {
            client: self.client,
        }
    }
    pub fn SpendLimit(&self) -> GenAdminOrganizationProjectsSpendLimitResource<'a> {
        GenAdminOrganizationProjectsSpendLimitResource {
            client: self.client,
        }
    }
    pub fn TextWatermarking(&self) -> GenAdminOrganizationProjectsTextWatermarkingResource<'a> {
        GenAdminOrganizationProjectsTextWatermarkingResource {
            client: self.client,
        }
    }
    pub fn Users(&self) -> GenAdminOrganizationProjectsUsersResource<'a> {
        GenAdminOrganizationProjectsUsersResource {
            client: self.client,
        }
    }
    pub fn PrepareArchive(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProject>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/archive",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Archive(&self, projectId: &str) -> Result<GenAdminOrganizationProject, Error> {
        self.PrepareArchive(projectId)?.Send(self.client).await
    }
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationProjectsCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProject>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["name", "external_key_id", "geography", "residency"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationProjectsCreateRequest,
    ) -> Result<GenAdminOrganizationProject, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationProjectsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationProject, true>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "include_archived", "limit"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationProjectsListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationProject, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProject>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(&self, projectId: &str) -> Result<GenAdminOrganizationProject, Error> {
        self.PrepareRetrieve(projectId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProject>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["external_key_id", "geography", "name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsUpdateRequest,
    ) -> Result<GenAdminOrganizationProject, Error> {
        self.PrepareUpdate(projectId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsApiKeysResource<'a> {
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        apiKeyId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsAPIKeyDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/api_keys/{api_key_id}",
                pathArgs: &[("project_id", projectId), ("api_key_id", apiKeyId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        apiKeyId: &str,
    ) -> Result<GenAdminOrganizationProjectsAPIKeyDeleteResponse, Error> {
        self.PrepareDelete(projectId, apiKeyId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsApiKeysListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationProjectsProjectAPIKey, true>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/api_keys",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "owner_project_access", "status"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsApiKeysListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationProjectsProjectAPIKey, true>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        apiKeyId: &str,
        params: &GenAdminOrganizationProjectsApiKeysRetrieveRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectAPIKey>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/api_keys/{api_key_id}",
                pathArgs: &[("project_id", projectId), ("api_key_id", apiKeyId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["include_disabled"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        apiKeyId: &str,
        params: &GenAdminOrganizationProjectsApiKeysRetrieveRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectAPIKey, Error> {
        self.PrepareRetrieve(projectId, apiKeyId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        apiKeyId: &str,
        params: &GenAdminOrganizationProjectsApiKeysUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectAPIKey>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/api_keys/{api_key_id}",
                pathArgs: &[("project_id", projectId), ("api_key_id", apiKeyId)],
                fixedQuery: &[],
                bodyKeys: &["expires_in_seconds", "scopes", "spend_limit"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        apiKeyId: &str,
        params: &GenAdminOrganizationProjectsApiKeysUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectAPIKey, Error> {
        self.PrepareUpdate(projectId, apiKeyId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsCertificatesResource<'a> {
    pub fn PrepareActivate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsCertificatesActivateRequest,
    ) -> Result<
        IndexedRequest<IndexedList<GenAdminOrganizationProjectsCertificateActivateResponse>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/certificates/activate",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["certificate_ids"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Activate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsCertificatesActivateRequest,
    ) -> Result<IndexedList<GenAdminOrganizationProjectsCertificateActivateResponse>, Error> {
        self.PrepareActivate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDeactivate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsCertificatesDeactivateRequest,
    ) -> Result<
        IndexedRequest<IndexedList<GenAdminOrganizationProjectsCertificateDeactivateResponse>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/certificates/deactivate",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["certificate_ids"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Deactivate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsCertificatesDeactivateRequest,
    ) -> Result<IndexedList<GenAdminOrganizationProjectsCertificateDeactivateResponse>, Error> {
        self.PrepareDeactivate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsCertificatesListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenAdminOrganizationProjectsCertificateListResponse, true>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/certificates",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsCertificatesListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationProjectsCertificateListResponse, true>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationProjectsDataRetentionResource<'a> {
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectDataRetention>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/data_retention",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectDataRetention, Error> {
        self.PrepareRetrieve(projectId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsDataRetentionUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectDataRetention>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/data_retention",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["retention_type"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsDataRetentionUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectDataRetention, Error> {
        self.PrepareUpdate(projectId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsGroupsResource<'a> {
    pub fn Roles(&self) -> GenAdminOrganizationProjectsGroupsRolesResource<'a> {
        GenAdminOrganizationProjectsGroupsRolesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsGroupsCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectGroup>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/groups",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["group_id", "role"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsGroupsCreateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectGroup, Error> {
        self.PrepareCreate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        groupId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsGroupDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/groups/{group_id}",
                pathArgs: &[("project_id", projectId), ("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        groupId: &str,
    ) -> Result<GenAdminOrganizationProjectsGroupDeleteResponse, Error> {
        self.PrepareDelete(projectId, groupId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsGroupsListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationProjectsProjectGroup, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/groups",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsGroupsListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationProjectsProjectGroup, false>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        groupId: &str,
        params: &GenAdminOrganizationProjectsGroupsRetrieveRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectGroup>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/groups/{group_id}",
                pathArgs: &[("project_id", projectId), ("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["group_type"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        groupId: &str,
        params: &GenAdminOrganizationProjectsGroupsRetrieveRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectGroup, Error> {
        self.PrepareRetrieve(projectId, groupId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsGroupsRolesResource<'a> {
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        groupId: &str,
        params: &GenAdminOrganizationProjectsGroupsRolesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsGroupsRoleCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/projects/{project_id}/groups/{group_id}/roles",
                pathArgs: &[("project_id", projectId), ("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &["role_id"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        groupId: &str,
        params: &GenAdminOrganizationProjectsGroupsRolesCreateRequest,
    ) -> Result<GenAdminOrganizationProjectsGroupsRoleCreateResponse, Error> {
        self.PrepareCreate(projectId, groupId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        groupId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsGroupsRoleDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/projects/{project_id}/groups/{group_id}/roles/{role_id}",
                pathArgs: &[
                    ("project_id", projectId),
                    ("group_id", groupId),
                    ("role_id", roleId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        groupId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationProjectsGroupsRoleDeleteResponse, Error> {
        self.PrepareDelete(projectId, groupId, roleId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        groupId: &str,
        params: &GenAdminOrganizationProjectsGroupsRolesListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationProjectsGroupsRoleListResponse, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/projects/{project_id}/groups/{group_id}/roles",
                pathArgs: &[("project_id", projectId), ("group_id", groupId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        groupId: &str,
        params: &GenAdminOrganizationProjectsGroupsRolesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationProjectsGroupsRoleListResponse, false>, Error>
    {
        self.PrepareList(projectId, groupId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        groupId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsGroupsRoleRetrieveResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/projects/{project_id}/groups/{group_id}/roles/{role_id}",
                pathArgs: &[
                    ("project_id", projectId),
                    ("group_id", groupId),
                    ("role_id", roleId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        groupId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationProjectsGroupsRoleRetrieveResponse, Error> {
        self.PrepareRetrieve(projectId, groupId, roleId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsHealthResource<'a> {
    pub fn AlertRules(&self) -> GenAdminOrganizationProjectsHealthAlertRulesResource<'a> {
        GenAdminOrganizationProjectsHealthAlertRulesResource {
            client: self.client,
        }
    }
    pub fn Alerts(&self) -> GenAdminOrganizationProjectsHealthAlertsResource<'a> {
        GenAdminOrganizationProjectsHealthAlertsResource {
            client: self.client,
        }
    }
}

impl<'a> GenAdminOrganizationProjectsHealthAlertRulesResource<'a> {
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlertRule>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/health/alert_rules",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["condition", "name", "enabled", "filters", "notifications"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesCreateRequest,
    ) -> Result<GenAdminOrganizationHealthHealthAlertRule, Error> {
        self.PrepareCreate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        alertRuleId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthDeletedHealthAlertRule>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/health/alert_rules/{alert_rule_id}",
                pathArgs: &[("project_id", projectId), ("alert_rule_id", alertRuleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["expected_version"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        alertRuleId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest,
    ) -> Result<GenAdminOrganizationHealthDeletedHealthAlertRule, Error> {
        self.PrepareDelete(projectId, alertRuleId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationHealthHealthAlertRule, true>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/health/alert_rules",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["enabled", "limit", "page", "type"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationHealthHealthAlertRule, true>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        alertRuleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlertRule>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/health/alert_rules/{alert_rule_id}",
                pathArgs: &[("project_id", projectId), ("alert_rule_id", alertRuleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        alertRuleId: &str,
    ) -> Result<GenAdminOrganizationHealthHealthAlertRule, Error> {
        self.PrepareRetrieve(projectId, alertRuleId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        alertRuleId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlertRule>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/health/alert_rules/{alert_rule_id}",
                pathArgs: &[("project_id", projectId), ("alert_rule_id", alertRuleId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "expected_version",
                    "condition",
                    "enabled",
                    "filters",
                    "name",
                    "notifications",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        alertRuleId: &str,
        params: &GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest,
    ) -> Result<GenAdminOrganizationHealthHealthAlertRule, Error> {
        self.PrepareUpdate(projectId, alertRuleId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsHealthAlertsResource<'a> {
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        alertId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationHealthHealthAlert>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/health/alerts/{alert_id}",
                pathArgs: &[("project_id", projectId), ("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        alertId: &str,
    ) -> Result<GenAdminOrganizationHealthHealthAlert, Error> {
        self.PrepareRetrieve(projectId, alertId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsHostedToolPermissionsResource<'a> {
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectHostedToolPermissions>, Error>
    {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/hosted_tool_permissions",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectHostedToolPermissions, Error> {
        self.PrepareRetrieve(projectId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectHostedToolPermissions>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/hosted_tool_permissions",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "code_interpreter",
                    "file_search",
                    "image_generation",
                    "mcp",
                    "web_search",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectHostedToolPermissions, Error> {
        self.PrepareUpdate(projectId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsModelPermissionsResource<'a> {
    pub fn PrepareDelete(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectModelPermissionsDeleted>, Error>
    {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/model_permissions",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectModelPermissionsDeleted, Error> {
        self.PrepareDelete(projectId)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectModelPermissions>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/model_permissions",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectModelPermissions, Error> {
        self.PrepareRetrieve(projectId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsModelPermissionsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectModelPermissions>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/model_permissions",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["mode", "model_ids"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsModelPermissionsUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectModelPermissions, Error> {
        self.PrepareUpdate(projectId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsRateLimitsResource<'a> {
    pub fn PrepareListRateLimits(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenAdminOrganizationProjectsProjectRateLimit, true>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/rate_limits",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "limit"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn ListRateLimits(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationProjectsProjectRateLimit, true>, Error> {
        self.PrepareListRateLimits(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdateRateLimit(
        &self,
        projectId: &str,
        rateLimitId: &str,
        params: &GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectRateLimit>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/rate_limits/{rate_limit_id}",
                pathArgs: &[("project_id", projectId), ("rate_limit_id", rateLimitId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "batch_1_day_max_input_tokens",
                    "max_audio_megabytes_per_1_minute",
                    "max_images_per_1_minute",
                    "max_requests_per_1_day",
                    "max_requests_per_1_minute",
                    "max_tokens_per_1_minute",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn UpdateRateLimit(
        &self,
        projectId: &str,
        rateLimitId: &str,
        params: &GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectRateLimit, Error> {
        self.PrepareUpdateRateLimit(projectId, rateLimitId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsRolesResource<'a> {
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsRolesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationRole>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/projects/{project_id}/roles",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["permissions", "role_name", "description"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsRolesCreateRequest,
    ) -> Result<GenAdminOrganizationRole, Error> {
        self.PrepareCreate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsRoleDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/projects/{project_id}/roles/{role_id}",
                pathArgs: &[("project_id", projectId), ("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationProjectsRoleDeleteResponse, Error> {
        self.PrepareDelete(projectId, roleId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsRolesListRequest,
    ) -> Result<IndexedRequest<IndexedNextPage<GenAdminOrganizationRole, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/projects/{project_id}/roles",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsRolesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationRole, false>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationRole>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/projects/{project_id}/roles/{role_id}",
                pathArgs: &[("project_id", projectId), ("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationRole, Error> {
        self.PrepareRetrieve(projectId, roleId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        roleId: &str,
        params: &GenAdminOrganizationProjectsRolesUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationRole>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/projects/{project_id}/roles/{role_id}",
                pathArgs: &[("project_id", projectId), ("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &["description", "permissions", "role_name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        roleId: &str,
        params: &GenAdminOrganizationProjectsRolesUpdateRequest,
    ) -> Result<GenAdminOrganizationRole, Error> {
        self.PrepareUpdate(projectId, roleId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsServiceAccountsResource<'a> {
    pub fn ApiKeys(&self) -> GenAdminOrganizationProjectsServiceAccountsApiKeysResource<'a> {
        GenAdminOrganizationProjectsServiceAccountsApiKeysResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsServiceAccountCreateResponse>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/service_accounts",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "name",
                    "create_service_account_only",
                    "expires_in_seconds",
                    "spend_limit",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsCreateRequest,
    ) -> Result<GenAdminOrganizationProjectsServiceAccountCreateResponse, Error> {
        self.PrepareCreate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        serviceAccountId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsServiceAccountDeleteResponse>, Error>
    {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/service_accounts/{service_account_id}",
                pathArgs: &[
                    ("project_id", projectId),
                    ("service_account_id", serviceAccountId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        serviceAccountId: &str,
    ) -> Result<GenAdminOrganizationProjectsServiceAccountDeleteResponse, Error> {
        self.PrepareDelete(projectId, serviceAccountId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenAdminOrganizationProjectsProjectServiceAccount, true>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/service_accounts",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationProjectsProjectServiceAccount, true>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        serviceAccountId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectServiceAccount>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/service_accounts/{service_account_id}",
                pathArgs: &[
                    ("project_id", projectId),
                    ("service_account_id", serviceAccountId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        serviceAccountId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectServiceAccount, Error> {
        self.PrepareRetrieve(projectId, serviceAccountId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        serviceAccountId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectServiceAccount>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/service_accounts/{service_account_id}",
                pathArgs: &[
                    ("project_id", projectId),
                    ("service_account_id", serviceAccountId),
                ],
                fixedQuery: &[],
                bodyKeys: &["name", "role"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        serviceAccountId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectServiceAccount, Error> {
        self.PrepareUpdate(projectId, serviceAccountId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsServiceAccountsApiKeysResource<'a> {
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        serviceAccountId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest,
    ) -> Result<
        IndexedRequest<GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(IndexedRoute {method:Method::POST,path:"/organization/projects/{project_id}/service_accounts/{service_account_id}/api_keys",pathArgs:&[("project_id",projectId), ("service_account_id",serviceAccountId)],fixedQuery:&[],bodyKeys:&["expires_in_seconds", "name", "scopes", "spend_limit"],queryKeys:&[],betaKey:None},values).map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        serviceAccountId: &str,
        params: &GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest,
    ) -> Result<GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse, Error> {
        self.PrepareCreate(projectId, serviceAccountId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsServiceTierSettingsResource<'a> {
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectServiceTierSettings>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/service_tier_settings",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectServiceTierSettings, Error> {
        self.PrepareRetrieve(projectId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectServiceTierSettings>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/service_tier_settings",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["default", "enabled_tiers"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectServiceTierSettings, Error> {
        self.PrepareUpdate(projectId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsSpendAlertsResource<'a> {
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsSpendAlertsCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectSpendAlert>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/spend_alerts",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "currency",
                    "interval",
                    "notification_channel",
                    "threshold_amount",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsSpendAlertsCreateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectSpendAlert, Error> {
        self.PrepareCreate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        alertId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectSpendAlertDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/spend_alerts/{alert_id}",
                pathArgs: &[("project_id", projectId), ("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        alertId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectSpendAlertDeleted, Error> {
        self.PrepareDelete(projectId, alertId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsSpendAlertsListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenAdminOrganizationProjectsProjectSpendAlert, true>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/spend_alerts",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsSpendAlertsListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationProjectsProjectSpendAlert, true>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        alertId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectSpendAlert>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/spend_alerts/{alert_id}",
                pathArgs: &[("project_id", projectId), ("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        alertId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectSpendAlert, Error> {
        self.PrepareRetrieve(projectId, alertId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        alertId: &str,
        params: &GenAdminOrganizationProjectsSpendAlertsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectSpendAlert>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/spend_alerts/{alert_id}",
                pathArgs: &[("project_id", projectId), ("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "currency",
                    "interval",
                    "notification_channel",
                    "threshold_amount",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        alertId: &str,
        params: &GenAdminOrganizationProjectsSpendAlertsUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectSpendAlert, Error> {
        self.PrepareUpdate(projectId, alertId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsSpendLimitResource<'a> {
    pub fn PrepareDelete(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectSpendLimitDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/spend_limit",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectSpendLimitDeleted, Error> {
        self.PrepareDelete(projectId)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectSpendLimit>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/spend_limit",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectSpendLimit, Error> {
        self.PrepareRetrieve(projectId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsSpendLimitUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectSpendLimit>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/spend_limit",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "currency",
                    "interval",
                    "threshold_amount",
                    "notification_channel",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsSpendLimitUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectSpendLimit, Error> {
        self.PrepareUpdate(projectId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsTextWatermarkingResource<'a> {
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectTextWatermarking>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/text_watermarking",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectTextWatermarking, Error> {
        self.PrepareRetrieve(projectId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsTextWatermarkingUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectTextWatermarking>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/text_watermarking",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["enabled_model_ids", "source"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsTextWatermarkingUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectTextWatermarking, Error> {
        self.PrepareUpdate(projectId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsUsersResource<'a> {
    pub fn Roles(&self) -> GenAdminOrganizationProjectsUsersRolesResource<'a> {
        GenAdminOrganizationProjectsUsersRolesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsUsersCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectUser>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/users",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &["role", "email", "user_id"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsUsersCreateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectUser, Error> {
        self.PrepareCreate(projectId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        userId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsUserDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/projects/{project_id}/users/{user_id}",
                pathArgs: &[("project_id", projectId), ("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        userId: &str,
    ) -> Result<GenAdminOrganizationProjectsUserDeleteResponse, Error> {
        self.PrepareDelete(projectId, userId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsUsersListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationProjectsProjectUser, true>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/users",
                pathArgs: &[("project_id", projectId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        params: &GenAdminOrganizationProjectsUsersListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationProjectsProjectUser, true>, Error> {
        self.PrepareList(projectId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        userId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectUser>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/projects/{project_id}/users/{user_id}",
                pathArgs: &[("project_id", projectId), ("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        userId: &str,
    ) -> Result<GenAdminOrganizationProjectsProjectUser, Error> {
        self.PrepareRetrieve(projectId, userId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        projectId: &str,
        userId: &str,
        params: &GenAdminOrganizationProjectsUsersUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsProjectUser>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/projects/{project_id}/users/{user_id}",
                pathArgs: &[("project_id", projectId), ("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &["role"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        projectId: &str,
        userId: &str,
        params: &GenAdminOrganizationProjectsUsersUpdateRequest,
    ) -> Result<GenAdminOrganizationProjectsProjectUser, Error> {
        self.PrepareUpdate(projectId, userId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationProjectsUsersRolesResource<'a> {
    pub fn PrepareCreate(
        &self,
        projectId: &str,
        userId: &str,
        params: &GenAdminOrganizationProjectsUsersRolesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsUsersRoleCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/projects/{project_id}/users/{user_id}/roles",
                pathArgs: &[("project_id", projectId), ("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &["role_id"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        projectId: &str,
        userId: &str,
        params: &GenAdminOrganizationProjectsUsersRolesCreateRequest,
    ) -> Result<GenAdminOrganizationProjectsUsersRoleCreateResponse, Error> {
        self.PrepareCreate(projectId, userId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        projectId: &str,
        userId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsUsersRoleDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/projects/{project_id}/users/{user_id}/roles/{role_id}",
                pathArgs: &[
                    ("project_id", projectId),
                    ("user_id", userId),
                    ("role_id", roleId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        projectId: &str,
        userId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationProjectsUsersRoleDeleteResponse, Error> {
        self.PrepareDelete(projectId, userId, roleId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        projectId: &str,
        userId: &str,
        params: &GenAdminOrganizationProjectsUsersRolesListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationProjectsUsersRoleListResponse, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/projects/{project_id}/users/{user_id}/roles",
                pathArgs: &[("project_id", projectId), ("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        projectId: &str,
        userId: &str,
        params: &GenAdminOrganizationProjectsUsersRolesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationProjectsUsersRoleListResponse, false>, Error>
    {
        self.PrepareList(projectId, userId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        projectId: &str,
        userId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationProjectsUsersRoleRetrieveResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/projects/{project_id}/users/{user_id}/roles/{role_id}",
                pathArgs: &[
                    ("project_id", projectId),
                    ("user_id", userId),
                    ("role_id", roleId),
                ],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        projectId: &str,
        userId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationProjectsUsersRoleRetrieveResponse, Error> {
        self.PrepareRetrieve(projectId, userId, roleId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationRolesResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationRolesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationRole>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/roles",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["permissions", "role_name", "description"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationRolesCreateRequest,
    ) -> Result<GenAdminOrganizationRole, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationRoleDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/roles/{role_id}",
                pathArgs: &[("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        roleId: &str,
    ) -> Result<GenAdminOrganizationRoleDeleteResponse, Error> {
        self.PrepareDelete(roleId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationRolesListRequest,
    ) -> Result<IndexedRequest<IndexedNextPage<GenAdminOrganizationRole, false>>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/roles",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationRolesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationRole, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationRole>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/roles/{role_id}",
                pathArgs: &[("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(&self, roleId: &str) -> Result<GenAdminOrganizationRole, Error> {
        self.PrepareRetrieve(roleId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        roleId: &str,
        params: &GenAdminOrganizationRolesUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationRole>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/roles/{role_id}",
                pathArgs: &[("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &["description", "permissions", "role_name"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        roleId: &str,
        params: &GenAdminOrganizationRolesUpdateRequest,
    ) -> Result<GenAdminOrganizationRole, Error> {
        self.PrepareUpdate(roleId, params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationSpendAlertsResource<'a> {
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationSpendAlertsCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationSpendAlert>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/spend_alerts",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "currency",
                    "interval",
                    "notification_channel",
                    "threshold_amount",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationSpendAlertsCreateRequest,
    ) -> Result<GenAdminOrganizationOrganizationSpendAlert, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        alertId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationSpendAlertDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/spend_alerts/{alert_id}",
                pathArgs: &[("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        alertId: &str,
    ) -> Result<GenAdminOrganizationOrganizationSpendAlertDeleted, Error> {
        self.PrepareDelete(alertId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationSpendAlertsListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationOrganizationSpendAlert, true>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/spend_alerts",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "before", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationSpendAlertsListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationOrganizationSpendAlert, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        alertId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationSpendAlert>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/spend_alerts/{alert_id}",
                pathArgs: &[("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        alertId: &str,
    ) -> Result<GenAdminOrganizationOrganizationSpendAlert, Error> {
        self.PrepareRetrieve(alertId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        alertId: &str,
        params: &GenAdminOrganizationSpendAlertsUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationSpendAlert>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/spend_alerts/{alert_id}",
                pathArgs: &[("alert_id", alertId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "currency",
                    "interval",
                    "notification_channel",
                    "threshold_amount",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        alertId: &str,
        params: &GenAdminOrganizationSpendAlertsUpdateRequest,
    ) -> Result<GenAdminOrganizationOrganizationSpendAlert, Error> {
        self.PrepareUpdate(alertId, params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationSpendLimitResource<'a> {
    pub fn PrepareDelete(
        &self,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationSpendLimitDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/spend_limit",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(&self) -> Result<GenAdminOrganizationOrganizationSpendLimitDeleted, Error> {
        self.PrepareDelete()?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationSpendLimit>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/spend_limit",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(&self) -> Result<GenAdminOrganizationOrganizationSpendLimit, Error> {
        self.PrepareRetrieve()?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        params: &GenAdminOrganizationSpendLimitUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationSpendLimit>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/spend_limit",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "currency",
                    "interval",
                    "threshold_amount",
                    "notification_channel",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        params: &GenAdminOrganizationSpendLimitUpdateRequest,
    ) -> Result<GenAdminOrganizationOrganizationSpendLimit, Error> {
        self.PrepareUpdate(params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationTextWatermarkingResource<'a> {
    pub fn PrepareRetrieve(
        &self,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationTextWatermarking>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/text_watermarking",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
    ) -> Result<GenAdminOrganizationOrganizationTextWatermarking, Error> {
        self.PrepareRetrieve()?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        params: &GenAdminOrganizationTextWatermarkingUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationTextWatermarking>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/text_watermarking",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["enabled_model_ids"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        params: &GenAdminOrganizationTextWatermarkingUpdateRequest,
    ) -> Result<GenAdminOrganizationOrganizationTextWatermarking, Error> {
        self.PrepareUpdate(params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationUsageResource<'a> {
    pub fn PrepareAudioSpeeches(
        &self,
        params: &GenAdminOrganizationUsageAudioSpeechesRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageAudioSpeechesResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/audio_speeches",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn AudioSpeeches(
        &self,
        params: &GenAdminOrganizationUsageAudioSpeechesRequest,
    ) -> Result<GenAdminOrganizationUsageAudioSpeechesResponse, Error> {
        self.PrepareAudioSpeeches(params)?.Send(self.client).await
    }
    pub fn PrepareAudioTranscriptions(
        &self,
        params: &GenAdminOrganizationUsageAudioTranscriptionsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageAudioTranscriptionsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/audio_transcriptions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn AudioTranscriptions(
        &self,
        params: &GenAdminOrganizationUsageAudioTranscriptionsRequest,
    ) -> Result<GenAdminOrganizationUsageAudioTranscriptionsResponse, Error> {
        self.PrepareAudioTranscriptions(params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareCodeInterpreterSessions(
        &self,
        params: &GenAdminOrganizationUsageCodeInterpreterSessionsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageCodeInterpreterSessionsResponse>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/code_interpreter_sessions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "page",
                    "project_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn CodeInterpreterSessions(
        &self,
        params: &GenAdminOrganizationUsageCodeInterpreterSessionsRequest,
    ) -> Result<GenAdminOrganizationUsageCodeInterpreterSessionsResponse, Error> {
        self.PrepareCodeInterpreterSessions(params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareCompletions(
        &self,
        params: &GenAdminOrganizationUsageCompletionsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageCompletionsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/completions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "api_source",
                    "batch",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Completions(
        &self,
        params: &GenAdminOrganizationUsageCompletionsRequest,
    ) -> Result<GenAdminOrganizationUsageCompletionsResponse, Error> {
        self.PrepareCompletions(params)?.Send(self.client).await
    }
    pub fn PrepareCosts(
        &self,
        params: &GenAdminOrganizationUsageCostsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageCostsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/costs",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "api_source",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "line_items",
                    "model_families",
                    "page",
                    "project_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Costs(
        &self,
        params: &GenAdminOrganizationUsageCostsRequest,
    ) -> Result<GenAdminOrganizationUsageCostsResponse, Error> {
        self.PrepareCosts(params)?.Send(self.client).await
    }
    pub fn PrepareDecisions(
        &self,
        params: &GenAdminOrganizationUsageDecisionsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageDecisionsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/decisions",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "batch",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Decisions(
        &self,
        params: &GenAdminOrganizationUsageDecisionsRequest,
    ) -> Result<GenAdminOrganizationUsageDecisionsResponse, Error> {
        self.PrepareDecisions(params)?.Send(self.client).await
    }
    pub fn PrepareEmbeddings(
        &self,
        params: &GenAdminOrganizationUsageEmbeddingsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageEmbeddingsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/embeddings",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Embeddings(
        &self,
        params: &GenAdminOrganizationUsageEmbeddingsRequest,
    ) -> Result<GenAdminOrganizationUsageEmbeddingsResponse, Error> {
        self.PrepareEmbeddings(params)?.Send(self.client).await
    }
    pub fn PrepareFileSearchCalls(
        &self,
        params: &GenAdminOrganizationUsageFileSearchCallsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageFileSearchCallsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/file_search_calls",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "page",
                    "project_ids",
                    "user_ids",
                    "vector_store_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn FileSearchCalls(
        &self,
        params: &GenAdminOrganizationUsageFileSearchCallsRequest,
    ) -> Result<GenAdminOrganizationUsageFileSearchCallsResponse, Error> {
        self.PrepareFileSearchCalls(params)?.Send(self.client).await
    }
    pub fn PrepareImages(
        &self,
        params: &GenAdminOrganizationUsageImagesRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageImagesResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/images",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "sizes",
                    "sources",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Images(
        &self,
        params: &GenAdminOrganizationUsageImagesRequest,
    ) -> Result<GenAdminOrganizationUsageImagesResponse, Error> {
        self.PrepareImages(params)?.Send(self.client).await
    }
    pub fn PrepareModerations(
        &self,
        params: &GenAdminOrganizationUsageModerationsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageModerationsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/moderations",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Moderations(
        &self,
        params: &GenAdminOrganizationUsageModerationsRequest,
    ) -> Result<GenAdminOrganizationUsageModerationsResponse, Error> {
        self.PrepareModerations(params)?.Send(self.client).await
    }
    pub fn PrepareVectorStores(
        &self,
        params: &GenAdminOrganizationUsageVectorStoresRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageVectorStoresResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/vector_stores",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "bucket_width",
                    "end_time",
                    "group_by",
                    "limit",
                    "page",
                    "project_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn VectorStores(
        &self,
        params: &GenAdminOrganizationUsageVectorStoresRequest,
    ) -> Result<GenAdminOrganizationUsageVectorStoresResponse, Error> {
        self.PrepareVectorStores(params)?.Send(self.client).await
    }
    pub fn PrepareWebSearchCalls(
        &self,
        params: &GenAdminOrganizationUsageWebSearchCallsRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsageWebSearchCallsResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/usage/web_search_calls",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[
                    "start_time",
                    "api_key_ids",
                    "bucket_width",
                    "context_levels",
                    "end_time",
                    "group_by",
                    "limit",
                    "models",
                    "page",
                    "project_ids",
                    "user_ids",
                ],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn WebSearchCalls(
        &self,
        params: &GenAdminOrganizationUsageWebSearchCallsRequest,
    ) -> Result<GenAdminOrganizationUsageWebSearchCallsResponse, Error> {
        self.PrepareWebSearchCalls(params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationUsersResource<'a> {
    pub fn Roles(&self) -> GenAdminOrganizationUsersRolesResource<'a> {
        GenAdminOrganizationUsersRolesResource {
            client: self.client,
        }
    }
    pub fn PrepareDelete(
        &self,
        userId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationUserDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/users/{user_id}",
                pathArgs: &[("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        userId: &str,
    ) -> Result<GenAdminOrganizationUserDeleteResponse, Error> {
        self.PrepareDelete(userId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationUsersListRequest,
    ) -> Result<IndexedRequest<IndexedPage<GenAdminOrganizationOrganizationUser, true>>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/users",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "emails", "limit"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationUsersListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationOrganizationUser, true>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        userId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationUser>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/users/{user_id}",
                pathArgs: &[("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        userId: &str,
    ) -> Result<GenAdminOrganizationOrganizationUser, Error> {
        self.PrepareRetrieve(userId)?.Send(self.client).await
    }
    pub fn PrepareUpdate(
        &self,
        userId: &str,
        params: &GenAdminOrganizationUsersUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationUser>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/users/{user_id}",
                pathArgs: &[("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &["developer_persona", "role", "role_id", "technical_level"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        userId: &str,
        params: &GenAdminOrganizationUsersUpdateRequest,
    ) -> Result<GenAdminOrganizationOrganizationUser, Error> {
        self.PrepareUpdate(userId, params)?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationUsersRolesResource<'a> {
    pub fn PrepareCreate(
        &self,
        userId: &str,
        params: &GenAdminOrganizationUsersRolesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsersRoleCreateResponse>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/users/{user_id}/roles",
                pathArgs: &[("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &["role_id"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        userId: &str,
        params: &GenAdminOrganizationUsersRolesCreateRequest,
    ) -> Result<GenAdminOrganizationUsersRoleCreateResponse, Error> {
        self.PrepareCreate(userId, params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        userId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsersRoleDeleteResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/users/{user_id}/roles/{role_id}",
                pathArgs: &[("user_id", userId), ("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        userId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationUsersRoleDeleteResponse, Error> {
        self.PrepareDelete(userId, roleId)?.Send(self.client).await
    }
    pub fn PrepareList(
        &self,
        userId: &str,
        params: &GenAdminOrganizationUsersRolesListRequest,
    ) -> Result<
        IndexedRequest<IndexedNextPage<GenAdminOrganizationUsersRoleListResponse, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/users/{user_id}/roles",
                pathArgs: &[("user_id", userId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        userId: &str,
        params: &GenAdminOrganizationUsersRolesListRequest,
    ) -> Result<IndexedNextPage<GenAdminOrganizationUsersRoleListResponse, false>, Error> {
        self.PrepareList(userId, params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        userId: &str,
        roleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationUsersRoleRetrieveResponse>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/users/{user_id}/roles/{role_id}",
                pathArgs: &[("user_id", userId), ("role_id", roleId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        userId: &str,
        roleId: &str,
    ) -> Result<GenAdminOrganizationUsersRoleRetrieveResponse, Error> {
        self.PrepareRetrieve(userId, roleId)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationWebhooksResource<'a> {
    pub fn EventTypes(&self) -> GenAdminOrganizationWebhooksEventTypesResource<'a> {
        GenAdminOrganizationWebhooksEventTypesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationWebhooksCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationWebhookEndpointWithSecret>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/webhook_endpoints",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &["event_types", "name", "url"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
        .map(IndexedRequest::NeverRetry)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationWebhooksCreateRequest,
    ) -> Result<GenAdminOrganizationOrganizationWebhookEndpointWithSecret, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        webhookEndpointId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationWebhookDeletion>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/webhook_endpoints/{webhook_endpoint_id}",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        webhookEndpointId: &str,
    ) -> Result<GenAdminOrganizationOrganizationWebhookDeletion, Error> {
        self.PrepareDelete(webhookEndpointId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationWebhooksListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenAdminOrganizationOrganizationWebhookEndpoint, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/webhook_endpoints",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationWebhooksListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationOrganizationWebhookEndpoint, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        webhookEndpointId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationWebhookEndpoint>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/webhook_endpoints/{webhook_endpoint_id}",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        webhookEndpointId: &str,
    ) -> Result<GenAdminOrganizationOrganizationWebhookEndpoint, Error> {
        self.PrepareRetrieve(webhookEndpointId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRotateSecret(
        &self,
        webhookEndpointId: &str,
        params: &GenAdminOrganizationWebhooksRotateSecretRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationWebhookEndpointWithSecret>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/webhook_endpoints/{webhook_endpoint_id}/rotate_secret",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &["keep_old_secret_active_for_24_hours"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
        .map(IndexedRequest::NeverRetry)
    }
    pub async fn RotateSecret(
        &self,
        webhookEndpointId: &str,
        params: &GenAdminOrganizationWebhooksRotateSecretRequest,
    ) -> Result<GenAdminOrganizationOrganizationWebhookEndpointWithSecret, Error> {
        self.PrepareRotateSecret(webhookEndpointId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareTest(
        &self,
        webhookEndpointId: &str,
        params: &GenAdminOrganizationWebhooksTestRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationWebhookTestResult>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/webhook_endpoints/{webhook_endpoint_id}/test",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &["event_type"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
        .map(IndexedRequest::NeverRetry)
    }
    pub async fn Test(
        &self,
        webhookEndpointId: &str,
        params: &GenAdminOrganizationWebhooksTestRequest,
    ) -> Result<GenAdminOrganizationOrganizationWebhookTestResult, Error> {
        self.PrepareTest(webhookEndpointId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        webhookEndpointId: &str,
        params: &GenAdminOrganizationWebhooksUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationWebhookEndpoint>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/webhook_endpoints/{webhook_endpoint_id}",
                pathArgs: &[("webhook_endpoint_id", webhookEndpointId)],
                fixedQuery: &[],
                bodyKeys: &["event_types", "name", "url"],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        webhookEndpointId: &str,
        params: &GenAdminOrganizationWebhooksUpdateRequest,
    ) -> Result<GenAdminOrganizationOrganizationWebhookEndpoint, Error> {
        self.PrepareUpdate(webhookEndpointId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationWebhooksEventTypesResource<'a> {
    pub fn PrepareList(
        &self,
    ) -> Result<IndexedRequest<GenAdminOrganizationOrganizationWebhookEventTypeList>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/webhook_event_types",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
    ) -> Result<GenAdminOrganizationOrganizationWebhookEventTypeList, Error> {
        self.PrepareList()?.Send(self.client).await
    }
}

impl<'a> GenAdminOrganizationWorkloadIdentityProvidersResource<'a> {
    pub fn FederationRules(
        &self,
    ) -> GenAdminOrganizationWorkloadIdentityProvidersFederationRulesResource<'a> {
        GenAdminOrganizationWorkloadIdentityProvidersFederationRulesResource {
            client: self.client,
        }
    }
    pub fn PrepareCreate(
        &self,
        params: &GenAdminOrganizationWorkloadIdentityProvidersCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationWorkloadIdentityProvider>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/workload_identity_providers",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[
                    "audience",
                    "issuer",
                    "name",
                    "type",
                    "attribute_transformations",
                    "description",
                    "enabled",
                    "verification",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        params: &GenAdminOrganizationWorkloadIdentityProvidersCreateRequest,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProvider, Error> {
        self.PrepareCreate(params)?.Send(self.client).await
    }
    pub fn PrepareDelete(
        &self,
        workloadIdentityProviderId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationWorkloadIdentityProviderDeleted>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::DELETE,
                path: "/organization/workload_identity_providers/{workload_identity_provider_id}",
                pathArgs: &[("workload_identity_provider_id", workloadIdentityProviderId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        workloadIdentityProviderId: &str,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProviderDeleted, Error> {
        self.PrepareDelete(workloadIdentityProviderId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        params: &GenAdminOrganizationWorkloadIdentityProvidersListRequest,
    ) -> Result<
        IndexedRequest<IndexedPage<GenAdminOrganizationWorkloadIdentityProvider, false>>,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/workload_identity_providers",
                pathArgs: &[],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &["after", "limit", "order"],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        params: &GenAdminOrganizationWorkloadIdentityProvidersListRequest,
    ) -> Result<IndexedPage<GenAdminOrganizationWorkloadIdentityProvider, false>, Error> {
        self.PrepareList(params)?.Send(self.client).await
    }
    pub fn PrepareRetrieve(
        &self,
        workloadIdentityProviderId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationWorkloadIdentityProvider>, Error> {
        let values = serde_json::json!({});
        PrepareIndexed(
            IndexedRoute {
                method: Method::GET,
                path: "/organization/workload_identity_providers/{workload_identity_provider_id}",
                pathArgs: &[("workload_identity_provider_id", workloadIdentityProviderId)],
                fixedQuery: &[],
                bodyKeys: &[],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        workloadIdentityProviderId: &str,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProvider, Error> {
        self.PrepareRetrieve(workloadIdentityProviderId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        workloadIdentityProviderId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationWorkloadIdentityProvider>, Error> {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(
            IndexedRoute {
                method: Method::POST,
                path: "/organization/workload_identity_providers/{workload_identity_provider_id}",
                pathArgs: &[("workload_identity_provider_id", workloadIdentityProviderId)],
                fixedQuery: &[],
                bodyKeys: &[
                    "attribute_transformations",
                    "audience",
                    "description",
                    "enabled",
                    "issuer",
                    "name",
                    "verification",
                ],
                queryKeys: &[],
                betaKey: None,
            },
            values,
        )
        .map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        workloadIdentityProviderId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProvider, Error> {
        self.PrepareUpdate(workloadIdentityProviderId, params)?
            .Send(self.client)
            .await
    }
}

impl<'a> GenAdminOrganizationWorkloadIdentityProvidersFederationRulesResource<'a> {
    pub fn PrepareCreate(
        &self,
        workloadIdentityProviderId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationWorkloadIdentityProvidersFederationRule>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(IndexedRoute {method:Method::POST,path:"/organization/workload_identity_providers/{workload_identity_provider_id}/federation_rules",pathArgs:&[("workload_identity_provider_id",workloadIdentityProviderId)],fixedQuery:&[],bodyKeys:&["attribute_matchers", "project_id", "service_account_id", "description", "enabled", "name", "permissions"],queryKeys:&[],betaKey:None},values).map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Create(
        &self,
        workloadIdentityProviderId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProvidersFederationRule, Error> {
        self.PrepareCreate(workloadIdentityProviderId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareDelete(
        &self,
        workloadIdentityProviderId: &str,
        workloadIdentityFederationRuleId: &str,
    ) -> Result<
        IndexedRequest<GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeleted>,
        Error,
    > {
        let values = serde_json::json!({});
        PrepareIndexed(IndexedRoute {method:Method::DELETE,path:"/organization/workload_identity_providers/{workload_identity_provider_id}/federation_rules/{workload_identity_federation_rule_id}",pathArgs:&[("workload_identity_provider_id",workloadIdentityProviderId), ("workload_identity_federation_rule_id",workloadIdentityFederationRuleId)],fixedQuery:&[],bodyKeys:&[],queryKeys:&[],betaKey:None},values).map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Delete(
        &self,
        workloadIdentityProviderId: &str,
        workloadIdentityFederationRuleId: &str,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeleted, Error> {
        self.PrepareDelete(workloadIdentityProviderId, workloadIdentityFederationRuleId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareList(
        &self,
        workloadIdentityProviderId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest,
    ) -> Result<
        IndexedRequest<
            IndexedPage<GenAdminOrganizationWorkloadIdentityProvidersFederationRule, false>,
        >,
        Error,
    > {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(IndexedRoute {method:Method::GET,path:"/organization/workload_identity_providers/{workload_identity_provider_id}/federation_rules",pathArgs:&[("workload_identity_provider_id",workloadIdentityProviderId)],fixedQuery:&[],bodyKeys:&[],queryKeys:&["after", "limit", "order", "service_account_id"],betaKey:None},values).map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn List(
        &self,
        workloadIdentityProviderId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest,
    ) -> Result<
        IndexedPage<GenAdminOrganizationWorkloadIdentityProvidersFederationRule, false>,
        Error,
    > {
        self.PrepareList(workloadIdentityProviderId, params)?
            .Send(self.client)
            .await
    }
    pub fn PrepareRetrieve(
        &self,
        workloadIdentityProviderId: &str,
        workloadIdentityFederationRuleId: &str,
    ) -> Result<IndexedRequest<GenAdminOrganizationWorkloadIdentityProvidersFederationRule>, Error>
    {
        let values = serde_json::json!({});
        PrepareIndexed(IndexedRoute {method:Method::GET,path:"/organization/workload_identity_providers/{workload_identity_provider_id}/federation_rules/{workload_identity_federation_rule_id}",pathArgs:&[("workload_identity_provider_id",workloadIdentityProviderId), ("workload_identity_federation_rule_id",workloadIdentityFederationRuleId)],fixedQuery:&[],bodyKeys:&[],queryKeys:&[],betaKey:None},values).map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Retrieve(
        &self,
        workloadIdentityProviderId: &str,
        workloadIdentityFederationRuleId: &str,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProvidersFederationRule, Error> {
        self.PrepareRetrieve(workloadIdentityProviderId, workloadIdentityFederationRuleId)?
            .Send(self.client)
            .await
    }
    pub fn PrepareUpdate(
        &self,
        workloadIdentityProviderId: &str,
        workloadIdentityFederationRuleId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest,
    ) -> Result<IndexedRequest<GenAdminOrganizationWorkloadIdentityProvidersFederationRule>, Error>
    {
        let values = serde_json::to_value(params)?;
        PrepareIndexed(IndexedRoute {method:Method::POST,path:"/organization/workload_identity_providers/{workload_identity_provider_id}/federation_rules/{workload_identity_federation_rule_id}",pathArgs:&[("workload_identity_provider_id",workloadIdentityProviderId), ("workload_identity_federation_rule_id",workloadIdentityFederationRuleId)],fixedQuery:&[],bodyKeys:&["attribute_matchers", "description", "enabled", "name", "permissions"],queryKeys:&[],betaKey:None},values).map(IndexedRequest::AdminAuthenticated)
    }
    pub async fn Update(
        &self,
        workloadIdentityProviderId: &str,
        workloadIdentityFederationRuleId: &str,
        params: &GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest,
    ) -> Result<GenAdminOrganizationWorkloadIdentityProvidersFederationRule, Error> {
        self.PrepareUpdate(
            workloadIdentityProviderId,
            workloadIdentityFederationRuleId,
            params,
        )?
        .Send(self.client)
        .await
    }
}

impl std::fmt::Debug for GenAdminOrganizationAdminAPIKeyCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminAPIKeyCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminAPIKeyDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminAPIKeyDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminAPIKeyObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminAPIKeyObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminApiKeysListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminApiKeysListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseActorAPIKeyTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseActorAPIKeyTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseActorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseActorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleBoundToResourceSourceLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseRoleBoundToResourceSourceLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationAuditLogListResponseRoleUnboundFromResourceSourceLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseRoleUnboundFromResourceSourceLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogsListRequestEventTypesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogsListRequestEventTypesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateActivateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateActivateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateDeactivateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateDeactivateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateListResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateListResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesRetrieveRequestIncludeItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesRetrieveRequestIncludeItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationDataRetentionUpdateRequestRetentionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationDataRetentionUpdateRequestRetentionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm0Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm0Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm1Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeArm1Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsTypeLiteral { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsTypeLiteral { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm0Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm0Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm1Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeArm1Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzureTypeLiteral { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzureTypeLiteral { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm0Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm0Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm1Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeArm1Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpTypeLiteral { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpTypeLiteral { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm0Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm0Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm1Literal { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeArm1Literal { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciTypeLiteral { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciTypeLiteral { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyPurposeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeyPurposeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysCreateRequestPurposeArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysCreateRequestPurposeArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysCreateRequestPurposeArm1Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysCreateRequestPurposeArm1Literal { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysCreateRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysCreateRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysListRequestPurposeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysListRequestPurposeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageConfigurationObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageConfigurationObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageConfigurationStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageConfigurationStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupGroupTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupGroupTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleCreateResponseGroupObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleCreateResponseGroupObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRolesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRolesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUserCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUserCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUserDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUserDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUserRetrieveResponseUserTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUserRetrieveResponseUserTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUsersListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUsersListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRulesListRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRulesListRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthDeletedHealthAlertRuleObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthDeletedHealthAlertRuleObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertRuleFiltersServiceTiersItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationHealthHealthAlertRuleFiltersServiceTiersItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertRuleObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertRuleObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteCreateParamsProjectRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteCreateParamsProjectRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteProjectRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteProjectRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInvitesCreateRequestRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInvitesCreateRequestRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationDataRetentionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationDataRetentionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationDataRetentionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationDataRetentionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlertCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendAlertCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlertDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendAlertDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlertIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendAlertIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlertNotificationChannelTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationOrganizationSpendAlertNotificationChannelTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlertObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendAlertObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendLimitDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendLimitDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendLimitNotificationChannelTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationOrganizationSpendLimitNotificationChannelTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendLimitObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendLimitObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationTextWatermarkingObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationTextWatermarkingObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationUserObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationUserObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationUserProjectsObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationUserProjectsObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationUserUserObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationUserUserObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookDeletionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookDeletionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookEndpointObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookEndpointObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookEndpointWithSecretObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationOrganizationWebhookEndpointWithSecretObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookEventTypeListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookEventTypeListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookTestResultObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookTestResultObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectAPIKeySpendLimitCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectAPIKeySpendLimitCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectAPIKeySpendLimitIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectAPIKeySpendLimitIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectApiKeySpendLimitEnforcementStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectApiKeySpendLimitEnforcementStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectResidencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectResidencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsAPIKeyDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsAPIKeyDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitCurrencyLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimitIntervalLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeysListRequestOwnerProjectAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsApiKeysListRequestOwnerProjectAccessLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeysListRequestStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsApiKeysListRequestStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateActivateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificateActivateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateDeactivateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsCertificateDeactivateResponseObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateListResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificateListResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificatesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificatesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCreateRequestResidencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCreateRequestResidencyLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsDataRetentionUpdateRequestRetentionTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsDataRetentionUpdateRequestRetentionTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRetrieveRequestGroupTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRetrieveRequestGroupTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleCreateResponseGroupObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsGroupsRoleCreateResponseGroupObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRoleCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRolesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRolesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFiltersServiceTiersItemLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFiltersServiceTiersItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRulesListRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRulesListRequestTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsModelPermissionsUpdateRequestModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsModelPermissionsUpdateRequestModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectAPIKeyObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectAPIKeyObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectAPIKeyOwnerProjectAccessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectAPIKeyOwnerProjectAccessLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectAPIKeyStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectAPIKeyStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectApiKeyOwnerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectApiKeyOwnerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectDataRetentionObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectDataRetentionObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectDataRetentionTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectDataRetentionTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectGroupGroupTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectGroupGroupTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectGroupObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectGroupObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectModelPermissionsDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsProjectModelPermissionsDeletedObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectModelPermissionsModeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectModelPermissionsModeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectModelPermissionsObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectModelPermissionsObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectRateLimitObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectRateLimitObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectServiceAccountObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectServiceAccountObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectServiceAccountRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectServiceAccountRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectServiceTierSettingsDefaultLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectServiceTierSettingsDefaultLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersArm0Literal
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersArm0Literal { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectServiceTierSettingsObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectServiceTierSettingsObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendAlertCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendAlertCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendAlertDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendAlertDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendAlertIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendAlertIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsProjectSpendAlertNotificationChannelTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsProjectSpendAlertNotificationChannelTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendAlertObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendAlertObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendLimitDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendLimitDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsProjectSpendLimitNotificationChannelTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsProjectSpendLimitNotificationChannelTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendLimitObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendLimitObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectTextWatermarkingObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectTextWatermarkingObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectTextWatermarkingSourceLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectTextWatermarkingSourceLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectUserObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectUserObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRoleDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRoleDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRolesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRolesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitCurrencyLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitIntervalLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimitIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKeyObjectLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKeyObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsServiceAccountCreateResponseObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountCreateResponseRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountCreateResponseRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsServiceAccountDeleteResponseObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponseObjectLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponseObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitCurrencyLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitIntervalLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimitIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsUpdateRequestRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsUpdateRequestRoleLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestDefaultLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestDefaultLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersArm0Literal
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersArm0Literal { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannelTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannelTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannelTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannelTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsCreateRequestCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsCreateRequestCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsCreateRequestIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsCreateRequestIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsUpdateRequestCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsUpdateRequestCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsUpdateRequestIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsUpdateRequestIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannelTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannelTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendLimitUpdateRequestCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendLimitUpdateRequestCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendLimitUpdateRequestIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendLimitUpdateRequestIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsTextWatermarkingUpdateRequestSourceLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsTextWatermarkingUpdateRequestSourceLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUserDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUserDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRoleCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRoleCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRolesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRolesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRoleDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRoleDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRoleObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRoleObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRolesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRolesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertCreateParamsNotificationChannelTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationSpendAlertCreateParamsNotificationChannelTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertUpdateParamsNotificationChannelTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationSpendAlertUpdateParamsNotificationChannelTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsCreateRequestCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsCreateRequestCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsCreateRequestIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsCreateRequestIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsUpdateRequestCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsUpdateRequestCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsUpdateRequestIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsUpdateRequestIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendLimitUpdateParamsNotificationChannelTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationSpendLimitUpdateParamsNotificationChannelTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendLimitUpdateRequestCurrencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendLimitUpdateRequestCurrencyLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendLimitUpdateRequestIntervalLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendLimitUpdateRequestIntervalLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioSpeechesRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioSpeechesRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioSpeechesRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioSpeechesRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioSpeechesResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioSpeechesResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioSpeechesResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioSpeechesResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioTranscriptionsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageAudioTranscriptionsRequestBucketWidthLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioTranscriptionsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageAudioTranscriptionsRequestGroupByItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioTranscriptionsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageAudioTranscriptionsResponseDataObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioTranscriptionsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioTranscriptionsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCodeInterpreterSessionsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageCodeInterpreterSessionsRequestBucketWidthLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCodeInterpreterSessionsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageCodeInterpreterSessionsRequestGroupByItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCodeInterpreterSessionsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageCodeInterpreterSessionsResponseDataObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCodeInterpreterSessionsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageCodeInterpreterSessionsResponseObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsRequestApiSourceLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsRequestApiSourceLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsRequestApiSourceLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsRequestApiSourceLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageDecisionsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageDecisionsRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageDecisionsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageDecisionsRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageDecisionsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageDecisionsResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageDecisionsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageDecisionsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageEmbeddingsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageEmbeddingsRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageEmbeddingsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageEmbeddingsRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageEmbeddingsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageEmbeddingsResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageEmbeddingsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageEmbeddingsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageFileSearchCallsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageFileSearchCallsRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageFileSearchCallsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageFileSearchCallsRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageFileSearchCallsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageFileSearchCallsResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageFileSearchCallsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageFileSearchCallsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesRequestSizesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesRequestSizesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesRequestSourcesItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesRequestSourcesItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageModerationsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageModerationsRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageModerationsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageModerationsRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageModerationsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageModerationsResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageModerationsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageModerationsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageVectorStoresRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageVectorStoresRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageVectorStoresRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageVectorStoresRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageVectorStoresResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageVectorStoresResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageVectorStoresResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageVectorStoresResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsRequestBucketWidthLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageWebSearchCallsRequestBucketWidthLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsRequestContextLevelsItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationUsageWebSearchCallsRequestContextLevelsItemLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsRequestGroupByItemLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageWebSearchCallsRequestGroupByItemLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageWebSearchCallsResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageWebSearchCallsResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUserDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUserDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRoleCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRoleCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRolesListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRolesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProviderDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProviderDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProviderObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProviderObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProviderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProviderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersCreateRequestTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationWorkloadIdentityProvidersCreateRequestTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeletedObjectLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRuleObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationWorkloadIdentityProvidersFederationRuleObjectLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequestOrderLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersListRequestOrderLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersListRequestOrderLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeUnion { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAwsPurposeUnion { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeUnion { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzurePurposeUnion { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeUnion { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcpPurposeUnion { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeUnion { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOciPurposeUnion { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationExternalKeysCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysCreateRequestPurposeUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysCreateRequestPurposeUnion { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsProjectServiceTierSettingsEnabledTiersUnion { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersUnion
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsServiceTierSettingsUpdateRequestEnabledTiersUnion { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsRequestModelFamiliesUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsRequestModelFamiliesUnion { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequestAttributeMatchersEntryUnion { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequestAttributeMatchersEntryUnion { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequestAttributeMatchersEntryUnion { fn fmt(&self, out:&mut std::fmt::Formatter<'_>)->std::fmt::Result { out.write_str("GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequestAttributeMatchersEntryUnion { .. }") } }
impl std::fmt::Debug for GenAdminOrganizationAdminAPIKey {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminAPIKey { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminAPIKeyCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminAPIKeyCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminAPIKeyDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminAPIKeyDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminApiKeyOwner {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminApiKeyOwner { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListParamsEffectiveAt {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListParamsEffectiveAt { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseAPIKeyCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseAPIKeyCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseAPIKeyCreatedData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseAPIKeyCreatedData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseAPIKeyDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseAPIKeyDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseAPIKeyUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseAPIKeyUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseAPIKeyUpdatedChangesRequested {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseAPIKeyUpdatedChangesRequested { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseActor {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseActor { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseActorAPIKey {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseActorAPIKey { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseActorSession {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseActorSession { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCertificateCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseCertificateCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCertificateDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseCertificateDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCertificateUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseCertificateUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCertificatesActivated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseCertificatesActivated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCertificatesDeactivated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseCertificatesDeactivated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreatedData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseCheckpointPermissionCreatedData { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseCheckpointPermissionDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseCheckpointPermissionDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseExternalKeyRegistered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseExternalKeyRegistered { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseExternalKeyRemoved {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseExternalKeyRemoved { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseExternalStorageRegistered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseExternalStorageRegistered { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseExternalStorageRegisteredData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseExternalStorageRegisteredData { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseExternalStorageRemoved {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseExternalStorageRemoved { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseGroupCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseGroupCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseGroupCreatedData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseGroupCreatedData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseGroupDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseGroupDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseGroupUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseGroupUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseGroupUpdatedChangesRequested {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseGroupUpdatedChangesRequested { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseIPAllowlistConfigActivated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseIPAllowlistConfigActivated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseIPAllowlistConfigDeactivated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseIPAllowlistConfigDeactivated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseIPAllowlistCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseIPAllowlistCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseIPAllowlistDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseIPAllowlistDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseIPAllowlistUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseIPAllowlistUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseInviteAccepted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseInviteAccepted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseInviteDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseInviteDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseInviteSent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseInviteSent { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseInviteSentData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseInviteSentData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseLoginFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseLoginFailed { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseLogoutFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseLogoutFailed { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseOrganizationUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseOrganizationUpdated { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationAuditLogListResponseOrganizationUpdatedChangesRequested
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseOrganizationUpdatedChangesRequested { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseProject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseProject { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseProjectArchived {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseProjectArchived { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseProjectCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseProjectCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseProjectCreatedData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseProjectCreatedData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseProjectDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseProjectDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseProjectUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseProjectUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseProjectUpdatedChangesRequested {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseProjectUpdatedChangesRequested { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRateLimitDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRateLimitDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRateLimitUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRateLimitUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRateLimitUpdatedChangesRequested {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseRateLimitUpdatedChangesRequested { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleAssignmentCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleAssignmentCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleAssignmentDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleAssignmentDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleBoundToResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleBoundToResource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleUnboundFromResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleUnboundFromResource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseRoleUpdatedChangesRequested {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseRoleUpdatedChangesRequested { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseScimDisabled {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseScimDisabled { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseScimEnabled {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseScimEnabled { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseServiceAccountCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseServiceAccountCreated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseServiceAccountCreatedData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseServiceAccountCreatedData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseServiceAccountDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseServiceAccountDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseServiceAccountUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseServiceAccountUpdated { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationAuditLogListResponseServiceAccountUpdatedChangesRequested
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseServiceAccountUpdatedChangesRequested { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseUserAdded {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseUserAdded { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseUserAddedData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseUserAddedData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseUserDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseUserDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseUserUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseUserUpdated { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseUserUpdatedChangesRequested {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogListResponseUserUpdatedChangesRequested { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderCreated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderCreated { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderDeleted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingCreated
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingCreated { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingDeleted
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingDeleted { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingUpdated
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderMappingUpdated { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderUpdated {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationAuditLogListResponseWorkloadIdentityProviderUpdated { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificate { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateActivateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateActivateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateActivateResponseCertificateDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateActivateResponseCertificateDetails { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateCertificateDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateCertificateDetails { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateDeactivateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateDeactivateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateDeactivateResponseCertificateDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateDeactivateResponseCertificateDetails { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateListResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificateListResponseCertificateDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificateListResponseCertificateDetails { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKey {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKey { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAws
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAws { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzure
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestAzure { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcp
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestGcp { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOci
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeyCreateParamsV1OrganizationExternalKeysPostRequestOci { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeyValidateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeyValidateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageConfiguration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageConfiguration { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroup {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroup { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupUpdateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupUpdateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsOrganizationGroupUser {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsOrganizationGroupUser { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleCreateResponseGroup {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleCreateResponseGroup { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleListResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleListResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleListResponseAssignmentSource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRoleRetrieveResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRoleRetrieveResponseAssignmentSource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUserCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUserCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUserDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUserDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUserRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUserRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleCreateParamsFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleCreateParamsFilters { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleCreateParamsNotifications {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleCreateParamsNotifications { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsEmail {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsEmail { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsWebhook {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleCreateParamsNotificationsWebhook { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleUpdateParamsFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleUpdateParamsFilters { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleUpdateParamsNotifications {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleUpdateParamsNotifications { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsEmail {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsEmail { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsWebhook {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRuleUpdateParamsNotificationsWebhook { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthDeletedHealthAlertRule {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthDeletedHealthAlertRule { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlert {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlert { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertDimensions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertDimensions { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertRule {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertRule { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertRuleFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertRuleFilters { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertRuleNotifications {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertRuleNotifications { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertRuleNotificationsEmail {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertRuleNotificationsEmail { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertRuleNotificationsWebhook {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertRuleNotificationsWebhook { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthHealthAlertWindow {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthHealthAlertWindow { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInvite {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInvite { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteCreateParamsProject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteCreateParamsProject { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInviteProject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInviteProject { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationDataRetention {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationDataRetention { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlert {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendAlert { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlertDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendAlertDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendAlertNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendAlertNotificationChannel { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendLimit { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendLimitDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendLimitDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendLimitEnforcement {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendLimitEnforcement { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationSpendLimitNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationSpendLimitNotificationChannel { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationTextWatermarking {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationTextWatermarking { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationUser {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationUser { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationUserProjects {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationUserProjects { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationUserUser {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationUserUser { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookDeletion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookDeletion { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookEndpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookEndpoint { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookEndpointWithSecret {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookEndpointWithSecret { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookEventTypeList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookEventTypeList { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOrganizationWebhookTestResult {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOrganizationWebhookTestResult { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProject { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectAPIKeySpendLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectAPIKeySpendLimit { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectApiKeySpendLimitEnforcement {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectApiKeySpendLimitEnforcement { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsAPIKeyDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsAPIKeyDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsApiKeyUpdateParamsSpendLimit { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateActivateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificateActivateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateActivateResponseCertificateDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsCertificateActivateResponseCertificateDetails { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateDeactivateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificateDeactivateResponse { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsCertificateDeactivateResponseCertificateDetails
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsCertificateDeactivateResponseCertificateDetails { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificateListResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificateListResponseCertificateDetails {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsCertificateListResponseCertificateDetails { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRoleCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleCreateResponseGroup {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRoleCreateResponseGroup { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRoleDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRoleListResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleListResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRoleListResponseAssignmentSource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRoleRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRoleRetrieveResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsGroupsRoleRetrieveResponseAssignmentSource { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRuleCreateParamsFilters { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotifications {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotifications { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsEmail {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsEmail { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsWebhook
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHealthAlertRuleCreateParamsNotificationsWebhook { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFilters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsFilters { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotifications {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotifications { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsEmail {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsEmail { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsWebhook
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHealthAlertRuleUpdateParamsNotificationsWebhook { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsCodeInterpreter
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsCodeInterpreter { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsFileSearch { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsImageGeneration
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsImageGeneration { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsMcp { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsHostedToolPermissionUpdateParamsWebSearch { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectAPIKey {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectAPIKey { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectApiKeyOwner {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectApiKeyOwner { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectApiKeyOwnerServiceAccount {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectApiKeyOwnerServiceAccount { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectApiKeyOwnerUser {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectApiKeyOwnerUser { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectDataRetention {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectDataRetention { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectGroup {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectGroup { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectHostedToolPermissions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectHostedToolPermissions { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectHostedToolPermissionsCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsProjectHostedToolPermissionsCodeInterpreter { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectHostedToolPermissionsFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectHostedToolPermissionsFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectHostedToolPermissionsImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsProjectHostedToolPermissionsImageGeneration { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectHostedToolPermissionsMcp {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectHostedToolPermissionsMcp { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectHostedToolPermissionsWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectHostedToolPermissionsWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectModelPermissions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectModelPermissions { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectModelPermissionsDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectModelPermissionsDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectRateLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectRateLimit { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectServiceAccount {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectServiceAccount { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectServiceTierSettings {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectServiceTierSettings { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendAlert {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendAlert { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendAlertDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendAlertDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendAlertNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendAlertNotificationChannel { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendLimit { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendLimitDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendLimitDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendLimitEnforcement {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendLimitEnforcement { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectSpendLimitNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectSpendLimitNotificationChannel { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectTextWatermarking {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectTextWatermarking { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsProjectUser {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsProjectUser { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRoleDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRoleDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountCreateParamsSpendLimit { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKey {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountCreateResponseAPIKey { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimit {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsServiceAccountsApiKeyCreateParamsSpendLimit { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsSpendAlertCreateParamsNotificationChannel { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsSpendAlertUpdateParamsNotificationChannel { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsSpendLimitUpdateParamsNotificationChannel { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUserDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUserDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRoleCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRoleCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRoleDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRoleDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRoleListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRoleListResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRoleListResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRoleListResponseAssignmentSource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRoleRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRoleRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRoleRetrieveResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationProjectsUsersRoleRetrieveResponseAssignmentSource { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationRole {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRole { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRoleDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRoleDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertCreateParamsNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertCreateParamsNotificationChannel { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertUpdateParamsNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertUpdateParamsNotificationChannel { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendLimitUpdateParamsNotificationChannel {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendLimitUpdateParamsNotificationChannel { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioSpeechesResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioSpeechesResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioSpeechesResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioSpeechesResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioTranscriptionsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioTranscriptionsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioTranscriptionsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioTranscriptionsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCodeInterpreterSessionsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCodeInterpreterSessionsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCodeInterpreterSessionsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCodeInterpreterSessionsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageDecisionsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageDecisionsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageDecisionsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageDecisionsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageEmbeddingsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageEmbeddingsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageEmbeddingsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageEmbeddingsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageFileSearchCallsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageFileSearchCallsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageFileSearchCallsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageFileSearchCallsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageModerationsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageModerationsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageModerationsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageModerationsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageVectorStoresResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageVectorStoresResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageVectorStoresResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageVectorStoresResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageWebSearchCallsResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageWebSearchCallsResponseData { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUserDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUserDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRoleCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRoleCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRoleDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRoleDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRoleListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRoleListResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRoleListResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRoleListResponseAssignmentSource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRoleRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRoleRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRoleRetrieveResponseAssignmentSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRoleRetrieveResponseAssignmentSource { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvider {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvider { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProviderAttributeTransformation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProviderAttributeTransformation { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationWorkloadIdentityProviderCreateParamsAttributeTransformation
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProviderCreateParamsAttributeTransformation { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProviderDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProviderDeleted { .. }")
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationWorkloadIdentityProviderUpdateParamsAttributeTransformation
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProviderUpdateParamsAttributeTransformation { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRule {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersFederationRule { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeleted { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminApiKeysCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminApiKeysCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminApiKeysDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminApiKeysDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminApiKeysListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminApiKeysListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAdminApiKeysRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAdminApiKeysRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAuditLogsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAuditLogsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesActivateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesActivateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesDeactivateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesDeactivateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCertificatesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCertificatesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationDataRetentionRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationDataRetentionRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationDataRetentionUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationDataRetentionUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalKeysValidateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalKeysValidateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationExternalStorageValidateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationExternalStorageValidateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRolesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRolesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRolesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRolesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRolesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRolesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsRolesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsRolesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUsersCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUsersCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUsersDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUsersDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUsersListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUsersListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGroupsUsersRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGroupsUsersRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRulesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRulesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRulesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRulesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRulesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRulesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRulesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRulesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertRulesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertRulesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationHealthAlertsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationHealthAlertsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInvitesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInvitesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInvitesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInvitesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInvitesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInvitesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationInvitesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationInvitesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeysDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsApiKeysDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeysListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsApiKeysListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeysRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsApiKeysRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsApiKeysUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsApiKeysUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsArchiveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsArchiveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificatesActivateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificatesActivateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificatesDeactivateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificatesDeactivateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCertificatesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCertificatesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsDataRetentionRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsDataRetentionRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsDataRetentionUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsDataRetentionUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRolesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRolesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRolesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRolesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRolesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRolesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsGroupsRolesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsGroupsRolesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRulesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRulesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRulesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRulesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRulesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRulesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHealthAlertsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHealthAlertsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHostedToolPermissionsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHostedToolPermissionsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsModelPermissionsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsModelPermissionsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsModelPermissionsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsModelPermissionsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsModelPermissionsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsModelPermissionsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRolesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRolesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRolesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRolesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRolesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRolesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRolesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRolesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsRolesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsRolesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceAccountsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceAccountsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceTierSettingsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceTierSettingsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendAlertsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendAlertsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendLimitDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendLimitDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendLimitRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendLimitRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsSpendLimitUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsSpendLimitUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsTextWatermarkingRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsTextWatermarkingRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsTextWatermarkingUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsTextWatermarkingUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRolesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRolesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRolesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRolesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRolesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRolesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersRolesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersRolesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationProjectsUsersUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationProjectsUsersUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRolesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRolesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRolesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRolesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRolesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRolesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRolesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRolesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationRolesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationRolesUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendAlertsUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendAlertsUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendLimitDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendLimitDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendLimitRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendLimitRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationSpendLimitUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationSpendLimitUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationTextWatermarkingRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationTextWatermarkingRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationTextWatermarkingUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationTextWatermarkingUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioSpeechesRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioSpeechesRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageAudioTranscriptionsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageAudioTranscriptionsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCodeInterpreterSessionsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCodeInterpreterSessionsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCompletionsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCompletionsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageCostsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageCostsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageDecisionsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageDecisionsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageEmbeddingsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageEmbeddingsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageFileSearchCallsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageFileSearchCallsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageImagesRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageImagesRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageModerationsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageModerationsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageVectorStoresRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageVectorStoresRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsageWebSearchCallsRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsageWebSearchCallsRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRolesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRolesCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRolesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRolesDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRolesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRolesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersRolesRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersRolesRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationUsersUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationUsersUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksEventTypesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksEventTypesListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksRotateSecretRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksRotateSecretRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksTestRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksTestRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWebhooksUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWebhooksUpdateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersCreateRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersDeleteRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesDeleteRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationWorkloadIdentityProvidersFederationRulesDeleteRequest { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesRetrieveRequest
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationWorkloadIdentityProvidersFederationRulesRetrieveRequest { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest { .. }",
        )
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersListRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersListRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersRetrieveRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersRetrieveRequest { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest { .. }")
    }
}
