// Generated native loopback route/request/response tests.
#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::AdminResources::*;
use serde_json::Value;

#[path = "IndexedSupport/AdminChecks.rs"]
mod AdminChecks;
#[tokio::test]
async fn PinnedAdminOrganizationAdminApiKeysCreateRoute() -> TestResult {
    let params: GenAdminOrganizationAdminApiKeysCreateRequest =
        serde_json::from_str(r#"{"name":"fixture","expires_in_seconds":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"expires_at":1,"object":"organization.admin_api_key","owner":{"fixture":true},"redacted_value":"fixture","last_used_at":1,"name":"fixture","value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"expires_at":1,"object":"organization.admin_api_key","owner":{"fixture":true},"redacted_value":"fixture","last_used_at":1,"name":"fixture","value":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture","expires_in_seconds":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture","expires_in_seconds":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture","expires_in_seconds":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationAdminApiKeysDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.admin_api_key.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Delete("fixture-key_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.admin_api_key.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/admin_api_keys/fixture-key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareDelete("fixture-key_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/admin_api_keys/fixture-key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/admin_api_keys/fixture-key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationAdminApiKeysListRoute() -> TestResult {
    let params: GenAdminOrganizationAdminApiKeysListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"expires_at":1,"object":"organization.admin_api_key","owner":{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture","last_used_at":1,"name":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"expires_at":1,"object":"organization.admin_api_key","owner":{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture","last_used_at":1,"name":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationAdminApiKeysRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"expires_at":1,"object":"organization.admin_api_key","owner":{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture","last_used_at":1,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Retrieve("fixture-key_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"expires_at":1,"object":"organization.admin_api_key","owner":{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture","last_used_at":1,"name":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys/fixture-key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareRetrieve("fixture-key_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys/fixture-key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys/fixture-key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationAuditLogsListRoute() -> TestResult {
    let params: GenAdminOrganizationAuditLogsListRequest = serde_json::from_str(
        r#"{"actor_emails":["fixture"],"actor_ids":["fixture"],"after":"fixture","before":"fixture","effective_at":{"gt":1,"gte":1,"lt":1,"lte":1},"event_types":["api_key.created"],"limit":1,"project_ids":["fixture"],"resource_ids":["fixture"],"tenant_only":true}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","effective_at":1,"type":"api_key.created","actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"id":"fixture","data":{"scopes":["fixture"]}},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"id":"fixture","changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]}},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"id":"fixture","certificate":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"id":"fixture","data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"}},"checkpoint.permission.deleted":{"id":"fixture"},"external_key.registered":{"id":"fixture","data":{"fixture":true}},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"id":"fixture","data":{"geography":"fixture","provider":{"fixture":true}}},"external_storage.removed":{"id":"fixture"},"group.created":{"id":"fixture","data":{"group_name":"fixture"}},"group.deleted":{"id":"fixture"},"group.updated":{"id":"fixture","changes_requested":{"group_name":"fixture"}},"invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"id":"fixture","data":{"email":"fixture","role":"fixture"}},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"id":"fixture","allowed_ips":["fixture"],"name":"fixture"},"ip_allowlist.deleted":{"id":"fixture","allowed_ips":["fixture"],"name":"fixture"},"ip_allowlist.updated":{"id":"fixture","allowed_ips":["fixture"]},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"id":"fixture","changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"}},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"id":"fixture","data":{"name":"fixture","title":"fixture"}},"project.deleted":{"id":"fixture"},"project.updated":{"id":"fixture","changes_requested":{"title":"fixture"}},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"id":"fixture","changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1}},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"id":"fixture","connector_id":"fixture","connector_name":"fixture","enabled":true,"permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"id":"fixture","connector_id":"fixture","connector_name":"fixture","enabled":true,"permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"id":"fixture","changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"}},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"id":"fixture","data":{"role":"fixture"}},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"id":"fixture","changes_requested":{"role":"fixture"}},"user.added":{"id":"fixture","data":{"role":"fixture"}},"user.deleted":{"id":"fixture"},"user.updated":{"id":"fixture","changes_requested":{"role":"fixture"}},"workload_identity_provider_mapping.created":{"id":"fixture","data":{"fixture":true},"identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"id":"fixture","changes_requested":{"fixture":true},"identity_provider_id":"fixture"},"workload_identity_provider.created":{"id":"fixture","data":{"fixture":true}},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"id":"fixture","changes_requested":{"fixture":true}}}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .AuditLogs()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","effective_at":1,"type":"api_key.created","actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"id":"fixture","data":{"scopes":["fixture"]}},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"id":"fixture","changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]}},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"id":"fixture","certificate":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"id":"fixture","data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"}},"checkpoint.permission.deleted":{"id":"fixture"},"external_key.registered":{"id":"fixture","data":{"fixture":true}},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"id":"fixture","data":{"geography":"fixture","provider":{"fixture":true}}},"external_storage.removed":{"id":"fixture"},"group.created":{"id":"fixture","data":{"group_name":"fixture"}},"group.deleted":{"id":"fixture"},"group.updated":{"id":"fixture","changes_requested":{"group_name":"fixture"}},"invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"id":"fixture","data":{"email":"fixture","role":"fixture"}},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"id":"fixture","allowed_ips":["fixture"],"name":"fixture"},"ip_allowlist.deleted":{"id":"fixture","allowed_ips":["fixture"],"name":"fixture"},"ip_allowlist.updated":{"id":"fixture","allowed_ips":["fixture"]},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"id":"fixture","changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"}},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"id":"fixture","data":{"name":"fixture","title":"fixture"}},"project.deleted":{"id":"fixture"},"project.updated":{"id":"fixture","changes_requested":{"title":"fixture"}},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"id":"fixture","changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1}},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"id":"fixture","connector_id":"fixture","connector_name":"fixture","enabled":true,"permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"id":"fixture","connector_id":"fixture","connector_name":"fixture","enabled":true,"permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"id":"fixture","changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"}},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"id":"fixture","data":{"role":"fixture"}},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"id":"fixture","changes_requested":{"role":"fixture"}},"user.added":{"id":"fixture","data":{"role":"fixture"}},"user.deleted":{"id":"fixture"},"user.updated":{"id":"fixture","changes_requested":{"role":"fixture"}},"workload_identity_provider_mapping.created":{"id":"fixture","data":{"fixture":true},"identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"id":"fixture","changes_requested":{"fixture":true},"identity_provider_id":"fixture"},"workload_identity_provider.created":{"id":"fixture","data":{"fixture":true}},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"id":"fixture","changes_requested":{"fixture":true}}}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(
            r#"[["actor_emails","fixture"],["actor_ids","fixture"],["after","fixture"],["before","fixture"],["effective_at[gt]","1"],["effective_at[gte]","1"],["effective_at[lt]","1"],["effective_at[lte]","1"],["event_types","api_key.created"],["limit","1"],["project_ids","fixture"],["resource_ids","fixture"],["tenant_only","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .AuditLogs()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(
            r#"[["actor_emails","fixture"],["actor_ids","fixture"],["after","fixture"],["before","fixture"],["effective_at[gt]","1"],["effective_at[gte]","1"],["effective_at[lt]","1"],["effective_at[lte]","1"],["event_types","api_key.created"],["limit","1"],["project_ids","fixture"],["resource_ids","fixture"],["tenant_only","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(
            r#"[["actor_emails","fixture"],["actor_ids","fixture"],["after","fixture"],["before","fixture"],["effective_at[gt]","1"],["effective_at[gte]","1"],["effective_at[lt]","1"],["effective_at[lte]","1"],["event_types","api_key.created"],["limit","1"],["project_ids","fixture"],["resource_ids","fixture"],["tenant_only","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationCertificatesActivateRoute() -> TestResult {
    let params: GenAdminOrganizationCertificatesActivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Certificates()
        .Activate(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareActivate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationCertificatesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationCertificatesCreateRequest =
        serde_json::from_str(r#"{"certificate":"fixture","name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"certificate","active":true}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Certificates()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"certificate","active":true}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"fixture","name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"fixture","name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"fixture","name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationCertificatesDeactivateRoute() -> TestResult {
    let params: GenAdminOrganizationCertificatesDeactivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Certificates()
        .Deactivate(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareDeactivate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationCertificatesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","object":"certificate.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Certificates()
        .Delete("fixture-certificate_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"id":"fixture","object":"certificate.deleted"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareDelete("fixture-certificate_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationCertificatesListRoute() -> TestResult {
    let params: GenAdminOrganizationCertificatesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.certificate"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Certificates()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.certificate"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationCertificatesRetrieveRoute() -> TestResult {
    let params: GenAdminOrganizationCertificatesRetrieveRequest =
        serde_json::from_str(r#"{"include":["content"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"certificate","active":true}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Certificates()
        .Retrieve("fixture-certificate_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"certificate","active":true}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[["include","content"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareRetrieve("fixture-certificate_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[["include","content"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[["include","content"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationCertificatesUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationCertificatesUpdateRequest =
        serde_json::from_str(r#"{"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"certificate","active":true}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Certificates()
        .Update("fixture-certificate_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"certificate","active":true}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareUpdate("fixture-certificate_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/fixture-certificate_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationDataRetentionRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .DataRetention()
        .Retrieve()
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .DataRetention()
        .PrepareRetrieve()?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationDataRetentionUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationDataRetentionUpdateRequest =
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .DataRetention()
        .Update(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .DataRetention()
        .PrepareUpdate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysCreateRoute() -> TestResult {
    let params: GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"external_id":"fixture","kms_arn":"fixture","name":"fixture","role_arn":"fixture","type":"aws","purpose":"ekm"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_id":"fixture","kms_arn":"fixture","name":"fixture","role_arn":"fixture","type":"aws","purpose":"ekm"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_id":"fixture","kms_arn":"fixture","name":"fixture","role_arn":"fixture","type":"aws","purpose":"ekm"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_id":"fixture","kms_arn":"fixture","name":"fixture","role_arn":"fixture","type":"aws","purpose":"ekm"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysCreateGcpVariant() -> TestResult {
    let params: GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"audience":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_project_id":"fixture","name":"fixture","type":"gcp","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","kms_key_version":"fixture","purpose":"ekm"}"#,
    )?;
    let mock = Mock::New(
        r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
    )?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audience":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_project_id":"fixture","name":"fixture","type":"gcp","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","kms_key_version":"fixture","purpose":"ekm"}"#,
        )?,
        None,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysCreateAzureVariant() -> TestResult {
    let params: GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"key_name":"fixture","name":"fixture","tenant_id":"fixture","type":"azure","vault_uri":"fixture","key_version":"fixture","purpose":"ekm"}"#,
    )?;
    let mock = Mock::New(
        r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
    )?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"key_name":"fixture","name":"fixture","tenant_id":"fixture","type":"azure","vault_uri":"fixture","key_version":"fixture","purpose":"ekm"}"#,
        )?,
        None,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysCreateOciVariant() -> TestResult {
    let params: GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"key_ocid":"fixture","name":"fixture","region":"fixture","type":"oci","vault_ocid":"fixture","key_version_ocid":"fixture","purpose":"ekm"}"#,
    )?;
    let mock = Mock::New(
        r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
    )?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"key_ocid":"fixture","name":"fixture","region":"fixture","type":"oci","vault_ocid":"fixture","key_version_ocid":"fixture","purpose":"ekm"}"#,
        )?,
        None,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Delete("fixture-external_key_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareDelete("fixture-external_key_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysListRoute() -> TestResult {
    let params: GenAdminOrganizationExternalKeysListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc","purpose":"ekm"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["purpose","ekm"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["purpose","ekm"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["purpose","ekm"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Retrieve("fixture-external_key_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","api_project_ids":["fixture"],"created_at":1,"name":"fixture","object":"fixture","type":"fixture","workspace_id":"fixture","audience":"fixture","external_id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareRetrieve("fixture-external_key_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalKeysValidateRoute() -> TestResult {
    let response = if false { "" } else { r#"{"status":"fixture"}"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Validate("fixture-external_key_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"status":"fixture"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareValidate("fixture-external_key_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys/fixture-external_key_id%2F%2B/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalStorageCreateRoute() -> TestResult {
    let params: GenAdminOrganizationExternalStorageCreateRequest =
        serde_json::from_str(r#"{"project_id":"fixture","provider":{"fixture":true}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_id":"fixture","provider":{"fixture":true}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_id":"fixture","provider":{"fixture":true}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_id":"fixture","provider":{"fixture":true}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalStorageDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.external_storage.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .Delete("fixture-external_storage_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.external_storage.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareDelete("fixture-external_storage_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalStorageListRoute() -> TestResult {
    let params: GenAdminOrganizationExternalStorageListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"order":"asc","project_id":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalStorageRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .Retrieve("fixture-external_storage_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareRetrieve("fixture-external_storage_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationExternalStorageValidateRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .Validate("fixture-external_storage_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareValidate("fixture-external_storage_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage/fixture-external_storage_id%2F%2B/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsCreateRoute() -> TestResult {
    let params: GenAdminOrganizationGroupsCreateRequest =
        serde_json::from_str(r#"{"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"group_type":"group","is_scim_managed":true,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"group_type":"group","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"group.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Delete("fixture-group_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"group.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareDelete("fixture-group_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsListRoute() -> TestResult {
    let params: GenAdminOrganizationGroupsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"group_type":"group","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client.Admin().Organization().Groups().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"group_type":"group","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"group_type":"group","is_scim_managed":true,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Retrieve("fixture-group_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"group_type":"group","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareRetrieve("fixture-group_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsRolesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationGroupsRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"group":{"id":"fixture","created_at":1,"name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .Create("fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"group":{"id":"fixture","created_at":1,"name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareCreate("fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsRolesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .Delete("fixture-group_id/+", "fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareDelete("fixture-group_id/+", "fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsRolesListRoute() -> TestResult {
    let params: GenAdminOrganizationGroupsRolesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .List("fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareList("fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsRolesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .Retrieve("fixture-group_id/+", "fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareRetrieve("fixture-group_id/+", "fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationGroupsUpdateRequest =
        serde_json::from_str(r#"{"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"is_scim_managed":true,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Update("fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareUpdate("fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsUsersCreateRoute() -> TestResult {
    let params: GenAdminOrganizationGroupsUsersCreateRequest =
        serde_json::from_str(r#"{"user_id":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"group_id":"fixture","object":"group.user","user_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .Create("fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"group_id":"fixture","object":"group.user","user_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"user_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .PrepareCreate("fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"user_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/fixture-group_id%2F%2B/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"user_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsUsersDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"group.user.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .Delete("fixture-group_id/+", "fixture-user_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"deleted":true,"object":"group.user.deleted"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .PrepareDelete("fixture-group_id/+", "fixture-user_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/fixture-group_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsUsersListRoute() -> TestResult {
    let params: GenAdminOrganizationGroupsUsersListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","email":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .List("fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","email":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/users",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .PrepareList("fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/users",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/users",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationGroupsUsersRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","email":"fixture","is_service_account":true,"name":"fixture","picture":"fixture","user_type":"user"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .Retrieve("fixture-group_id/+", "fixture-user_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","email":"fixture","is_service_account":true,"name":"fixture","picture":"fixture","user_type":"user"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .PrepareRetrieve("fixture-group_id/+", "fixture-user_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/fixture-group_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationHealthAlertRulesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationHealthAlertRulesCreateRequest = serde_json::from_str(
        r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationHealthAlertRulesDeleteRoute() -> TestResult {
    let params: GenAdminOrganizationHealthAlertRulesDeleteRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"health.alert_rule.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Delete("fixture-alert_rule_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"health.alert_rule.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareDelete("fixture-alert_rule_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationHealthAlertRulesListRoute() -> TestResult {
    let params: GenAdminOrganizationHealthAlertRulesListRequest =
        serde_json::from_str(r#"{"enabled":true,"limit":1,"page":"fixture","type":"error_rate"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","fixture"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","fixture"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","fixture"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationHealthAlertRulesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Retrieve("fixture-alert_rule_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareRetrieve("fixture-alert_rule_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationHealthAlertRulesUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationHealthAlertRulesUpdateRequest = serde_json::from_str(
        r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Update("fixture-alert_rule_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareUpdate("fixture-alert_rule_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationHealthAlertsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","alert_rule_id":"fixture","created_at":1,"dimensions":{"model":"fixture","project_id":"fixture","service_tier":"fixture","http_status":1,"observability_tag":"fixture"},"measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1},"group_by":["fixture"]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Health()
        .Alerts()
        .Retrieve("fixture-alert_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","alert_rule_id":"fixture","created_at":1,"dimensions":{"model":"fixture","project_id":"fixture","service_tier":"fixture","http_status":1,"observability_tag":"fixture"},"measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1},"group_by":["fixture"]}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Health()
        .Alerts()
        .PrepareRetrieve("fixture-alert_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationInvitesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationInvitesCreateRequest = serde_json::from_str(
        r#"{"email":"fixture","role":"reader","projects":[{"id":"fixture","role":"member"}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"email":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted","accepted_at":1,"expires_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Invites()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"email":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted","accepted_at":1,"expires_at":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/invites",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"email":"fixture","role":"reader","projects":[{"id":"fixture","role":"member"}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Invites()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/invites",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"email":"fixture","role":"reader","projects":[{"id":"fixture","role":"member"}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/invites",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"email":"fixture","role":"reader","projects":[{"id":"fixture","role":"member"}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationInvitesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.invite.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Invites()
        .Delete("fixture-invite_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.invite.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/invites/fixture-invite_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Invites()
        .PrepareDelete("fixture-invite_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/invites/fixture-invite_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/invites/fixture-invite_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationInvitesListRoute() -> TestResult {
    let params: GenAdminOrganizationInvitesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"email":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted","accepted_at":1,"expires_at":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Invites()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"email":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted","accepted_at":1,"expires_at":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Invites()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationInvitesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"email":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted","accepted_at":1,"expires_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Invites()
        .Retrieve("fixture-invite_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"email":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted","accepted_at":1,"expires_at":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites/fixture-invite_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Invites()
        .PrepareRetrieve("fixture-invite_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites/fixture-invite_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites/fixture-invite_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsApiKeysDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.project.api_key.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .Delete("fixture-project_id/+", "fixture-api_key_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.project.api_key.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareDelete("fixture-project_id/+", "fixture-api_key_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsApiKeysListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsApiKeysListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"owner_project_access":"active","status":"active"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"id":"fixture","created_at":1,"name":"fixture","role":"fixture"},"type":"user","user":{"id":"fixture","created_at":1,"email":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","deleted_at":1,"expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"id":"fixture","created_at":1,"name":"fixture","role":"fixture"},"type":"user","user":{"id":"fixture","created_at":1,"email":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","deleted_at":1,"expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["owner_project_access","active"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["owner_project_access","active"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["owner_project_access","active"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsApiKeysRetrieveRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsApiKeysRetrieveRequest =
        serde_json::from_str(r#"{"include_disabled":true}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"id":"fixture","created_at":1,"name":"fixture","role":"fixture"},"type":"user","user":{"id":"fixture","created_at":1,"email":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","deleted_at":1,"expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .Retrieve("fixture-project_id/+", "fixture-api_key_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"id":"fixture","created_at":1,"name":"fixture","role":"fixture"},"type":"user","user":{"id":"fixture","created_at":1,"email":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","deleted_at":1,"expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[["include_disabled","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareRetrieve("fixture-project_id/+", "fixture-api_key_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[["include_disabled","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[["include_disabled","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsApiKeysUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsApiKeysUpdateRequest = serde_json::from_str(
        r#"{"expires_in_seconds":1,"scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"id":"fixture","created_at":1,"name":"fixture","role":"fixture"},"type":"user","user":{"id":"fixture","created_at":1,"email":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","deleted_at":1,"expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .Update("fixture-project_id/+", "fixture-api_key_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"id":"fixture","created_at":1,"name":"fixture","role":"fixture"},"type":"user","user":{"id":"fixture","created_at":1,"email":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","deleted_at":1,"expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareUpdate("fixture-project_id/+", "fixture-api_key_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/api_keys/fixture-api_key_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsArchiveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Archive("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/archive",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareArchive("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/archive",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/archive",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsCertificatesActivateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsCertificatesActivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .Activate("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareActivate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsCertificatesDeactivateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsCertificatesDeactivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .Deactivate("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareDeactivate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsCertificatesListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsCertificatesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.project.certificate"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"name":"fixture","object":"organization.project.certificate"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/certificates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsCreateRequest = serde_json::from_str(
        r#"{"name":"fixture","external_key_id":"fixture","geography":"fixture","residency":"GLOBAL"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","external_key_id":"fixture","geography":"fixture","residency":"GLOBAL"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","external_key_id":"fixture","geography":"fixture","residency":"GLOBAL"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","external_key_id":"fixture","geography":"fixture","residency":"GLOBAL"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsDataRetentionRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"object":"project.data_retention","type":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .DataRetention()
        .Retrieve("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .DataRetention()
        .PrepareRetrieve("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsDataRetentionUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsDataRetentionUpdateRequest =
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"project.data_retention","type":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .DataRetention()
        .Update("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .DataRetention()
        .PrepareUpdate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsGroupsCreateRequest =
        serde_json::from_str(r#"{"group_id":"fixture","role":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Create("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"group_id":"fixture","role":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .PrepareCreate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"group_id":"fixture","role":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"group_id":"fixture","role":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"project.group.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Delete("fixture-project_id/+", "fixture-group_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"deleted":true,"object":"project.group.deleted"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .PrepareDelete("fixture-project_id/+", "fixture-group_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsGroupsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsRetrieveRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsGroupsRetrieveRequest =
        serde_json::from_str(r#"{"group_type":"group"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Retrieve("fixture-project_id/+", "fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[["group_type","group"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .PrepareRetrieve("fixture-project_id/+", "fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[["group_type","group"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B",
        serde_json::from_str(r#"[["group_type","group"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsRolesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsGroupsRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"group":{"id":"fixture","created_at":1,"name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .Create("fixture-project_id/+", "fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"group":{"id":"fixture","created_at":1,"name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareCreate("fixture-project_id/+", "fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsRolesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .Delete(
            "fixture-project_id/+",
            "fixture-group_id/+",
            "fixture-role_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareDelete(
            "fixture-project_id/+",
            "fixture-group_id/+",
            "fixture-role_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsRolesListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsGroupsRolesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .List("fixture-project_id/+", "fixture-group_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareList("fixture-project_id/+", "fixture-group_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsGroupsRolesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .Retrieve(
            "fixture-project_id/+",
            "fixture-group_id/+",
            "fixture-role_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareRetrieve(
            "fixture-project_id/+",
            "fixture-group_id/+",
            "fixture-role_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/groups/fixture-group_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHealthAlertRulesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsHealthAlertRulesCreateRequest = serde_json::from_str(
        r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Create("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareCreate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"name":"fixture","enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHealthAlertRulesDeleteRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"health.alert_rule.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Delete("fixture-project_id/+", "fixture-alert_rule_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"health.alert_rule.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareDelete("fixture-project_id/+", "fixture-alert_rule_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHealthAlertRulesListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsHealthAlertRulesListRequest =
        serde_json::from_str(r#"{"enabled":true,"limit":1,"page":"fixture","type":"error_rate"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","fixture"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","fixture"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","fixture"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHealthAlertRulesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Retrieve("fixture-project_id/+", "fixture-alert_rule_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareRetrieve("fixture-project_id/+", "fixture-alert_rule_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHealthAlertRulesUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest = serde_json::from_str(
        r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Update("fixture-project_id/+", "fixture-alert_rule_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareUpdate("fixture-project_id/+", "fixture-alert_rule_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alert_rules/fixture-alert_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"fixture":true},"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHealthAlertsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","alert_rule_id":"fixture","created_at":1,"dimensions":{"model":"fixture","project_id":"fixture","service_tier":"fixture","http_status":1,"observability_tag":"fixture"},"measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1},"group_by":["fixture"]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .Alerts()
        .Retrieve("fixture-project_id/+", "fixture-alert_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","alert_rule_id":"fixture","created_at":1,"dimensions":{"model":"fixture","project_id":"fixture","service_tier":"fixture","http_status":1,"observability_tag":"fixture"},"measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1},"group_by":["fixture"]}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .Alerts()
        .PrepareRetrieve("fixture-project_id/+", "fixture-alert_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/health/alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHostedToolPermissionsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .Retrieve("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .PrepareRetrieve("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsHostedToolPermissionsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest =
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .Update("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .PrepareUpdate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsListRequest =
        serde_json::from_str(r#"{"after":"fixture","include_archived":true,"limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[["after","fixture"],["include_archived","true"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[["after","fixture"],["include_archived","true"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[["after","fixture"],["include_archived","true"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsModelPermissionsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"project.model_permissions.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .Delete("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"deleted":true,"object":"project.model_permissions.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .PrepareDelete("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsModelPermissionsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .Retrieve("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .PrepareRetrieve("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsModelPermissionsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsModelPermissionsUpdateRequest =
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["fixture"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .Update("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .PrepareUpdate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRateLimitsListRateLimitsRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest =
        serde_json::from_str(r#"{"after":"fixture","before":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit","batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .ListRateLimits("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit","batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/rate_limits",
        serde_json::from_str(r#"[["after","fixture"],["before","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .PrepareListRateLimits("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/rate_limits",
        serde_json::from_str(r#"[["after","fixture"],["before","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/rate_limits",
        serde_json::from_str(r#"[["after","fixture"],["before","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRateLimitsUpdateRateLimitRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest =
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit","batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .UpdateRateLimit("fixture-project_id/+", "fixture-rate_limit_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit","batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/rate_limits/fixture-rate_limit_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .PrepareUpdateRateLimit("fixture-project_id/+", "fixture-rate_limit_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/rate_limits/fixture-rate_limit_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/rate_limits/fixture-rate_limit_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Retrieve("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareRetrieve("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRolesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsRolesCreateRequest = serde_json::from_str(
        r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .Create("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareCreate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRolesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"role.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .Delete("fixture-project_id/+", "fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"role.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareDelete("fixture-project_id/+", "fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRolesListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsRolesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRolesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .Retrieve("fixture-project_id/+", "fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareRetrieve("fixture-project_id/+", "fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsRolesUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsRolesUpdateRequest = serde_json::from_str(
        r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .Update("fixture-project_id/+", "fixture-role_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareUpdate("fixture-project_id/+", "fixture-role_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceAccountsApiKeysCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest =
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"fixture","scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account.api_key","value":"fixture","expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .ApiKeys()
        .Create(
            "fixture-project_id/+",
            "fixture-service_account_id/+",
            &params,
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account.api_key","value":"fixture","expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"fixture","scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .ApiKeys()
        .PrepareCreate(
            "fixture-project_id/+",
            "fixture-service_account_id/+",
            &params,
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"fixture","scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"fixture","scopes":["fixture"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceAccountsCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsServiceAccountsCreateRequest = serde_json::from_str(
        r#"{"name":"fixture","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","api_key":{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account.api_key","value":"fixture","expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1}},"created_at":1,"name":"fixture","object":"organization.project.service_account","role":"member"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .Create("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","api_key":{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account.api_key","value":"fixture","expires_at":1,"spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1}},"created_at":1,"name":"fixture","object":"organization.project.service_account","role":"member"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .PrepareCreate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceAccountsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.project.service_account.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .Delete("fixture-project_id/+", "fixture-service_account_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.project.service_account.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .PrepareDelete("fixture-project_id/+", "fixture-service_account_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceAccountsListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsServiceAccountsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account","role":"owner"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account","role":"owner"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceAccountsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account","role":"owner"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .Retrieve("fixture-project_id/+", "fixture-service_account_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account","role":"owner"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .PrepareRetrieve("fixture-project_id/+", "fixture-service_account_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceAccountsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsServiceAccountsUpdateRequest =
        serde_json::from_str(r#"{"name":"fixture","role":"member"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account","role":"owner"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .Update(
            "fixture-project_id/+",
            "fixture-service_account_id/+",
            &params,
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"name":"fixture","object":"organization.project.service_account","role":"owner"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture","role":"member"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .PrepareUpdate(
            "fixture-project_id/+",
            "fixture-service_account_id/+",
            &params,
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture","role":"member"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_accounts/fixture-service_account_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture","role":"member"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceTierSettingsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .Retrieve("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .PrepareRetrieve("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsServiceTierSettingsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest =
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .Update("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .PrepareUpdate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendAlertsCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsSpendAlertsCreateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Create("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareCreate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendAlertsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"project.spend_alert.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Delete("fixture-project_id/+", "fixture-alert_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"project.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareDelete("fixture-project_id/+", "fixture-alert_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendAlertsListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsSpendAlertsListRequest =
        serde_json::from_str(r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendAlertsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Retrieve("fixture-project_id/+", "fixture-alert_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareRetrieve("fixture-project_id/+", "fixture-alert_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendAlertsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Update("fixture-project_id/+", "fixture-alert_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareUpdate("fixture-project_id/+", "fixture-alert_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendLimitDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"project.spend_limit.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .Delete("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"deleted":true,"object":"project.spend_limit.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .PrepareDelete("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendLimitRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"project.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .Retrieve("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"project.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .PrepareRetrieve("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsSpendLimitUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsSpendLimitUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"project.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .Update("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"project.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .PrepareUpdate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsTextWatermarkingRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .Retrieve("fixture-project_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .PrepareRetrieve("fixture-project_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsTextWatermarkingUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsTextWatermarkingUpdateRequest = serde_json::from_str(
        r#"{"enabled_model_ids":["fixture"],"source":"organization_default"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .Update("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"source":"organization_default"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .PrepareUpdate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"source":"organization_default"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"source":"organization_default"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsUpdateRequest = serde_json::from_str(
        r#"{"external_key_id":"fixture","geography":"fixture","name":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Update("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"object":"organization.project","archived_at":1,"external_key_id":"fixture","name":"fixture","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_key_id":"fixture","geography":"fixture","name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareUpdate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_key_id":"fixture","geography":"fixture","name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_key_id":"fixture","geography":"fixture","name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsUsersCreateRequest =
        serde_json::from_str(r#"{"role":"fixture","email":"fixture","user_id":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Create("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"fixture","email":"fixture","user_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareCreate("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"fixture","email":"fixture","user_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"fixture","email":"fixture","user_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.project.user.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Delete("fixture-project_id/+", "fixture-user_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.project.user.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareDelete("fixture-project_id/+", "fixture-user_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsUsersListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .List("fixture-project_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/users",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareList("fixture-project_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/users",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/users",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Retrieve("fixture-project_id/+", "fixture-user_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareRetrieve("fixture-project_id/+", "fixture-user_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersRolesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"user.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .Create("fixture-project_id/+", "fixture-user_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"object":"user.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareCreate("fixture-project_id/+", "fixture-user_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersRolesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .Delete(
            "fixture-project_id/+",
            "fixture-user_id/+",
            "fixture-role_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareDelete(
            "fixture-project_id/+",
            "fixture-user_id/+",
            "fixture-role_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersRolesListRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsUsersRolesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .List("fixture-project_id/+", "fixture-user_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareList("fixture-project_id/+", "fixture-user_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersRolesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .Retrieve(
            "fixture-project_id/+",
            "fixture-user_id/+",
            "fixture-role_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareRetrieve(
            "fixture-project_id/+",
            "fixture-user_id/+",
            "fixture-role_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationProjectsUsersUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationProjectsUsersUpdateRequest =
        serde_json::from_str(r#"{"role":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Update("fixture-project_id/+", "fixture-user_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","added_at":1,"object":"organization.project.user","role":"fixture","email":"fixture","name":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareUpdate("fixture-project_id/+", "fixture-user_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/fixture-project_id%2F%2B/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationRolesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationRolesCreateRequest = serde_json::from_str(
        r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Roles()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["fixture"],"role_name":"fixture","description":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationRolesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"role.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Roles()
        .Delete("fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"role.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareDelete("fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationRolesListRoute() -> TestResult {
    let params: GenAdminOrganizationRolesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client.Admin().Organization().Roles().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client.Admin().Organization().Roles().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationRolesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Roles()
        .Retrieve("fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareRetrieve("fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationRolesUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationRolesUpdateRequest = serde_json::from_str(
        r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Roles()
        .Update("fixture-role_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareUpdate("fixture-role_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"fixture","permissions":["fixture"],"role_name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendAlertsCreateRoute() -> TestResult {
    let params: GenAdminOrganizationSpendAlertsCreateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendAlertsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.spend_alert.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .Delete("fixture-alert_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareDelete("fixture-alert_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendAlertsListRoute() -> TestResult {
    let params: GenAdminOrganizationSpendAlertsListRequest =
        serde_json::from_str(r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendAlertsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .Retrieve("fixture-alert_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareRetrieve("fixture-alert_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendAlertsUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .Update("fixture-alert_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareUpdate("fixture-alert_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts/fixture-alert_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"},"threshold_amount":1}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendLimitDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"organization.spend_limit.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client.Admin().Organization().SpendLimit().Delete().await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"deleted":true,"object":"organization.spend_limit.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client.Admin().Organization().SpendLimit().PrepareDelete()?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendLimitRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"organization.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .SpendLimit()
        .Retrieve()
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"organization.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .SpendLimit()
        .PrepareRetrieve()?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationSpendLimitUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationSpendLimitUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"organization.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .SpendLimit()
        .Update(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","object":"organization.spend_limit","threshold_amount":1,"notification_channel":{"recipients":["fixture"],"type":"email","subject_prefix":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .SpendLimit()
        .PrepareUpdate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["fixture"],"subject_prefix":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationTextWatermarkingRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .TextWatermarking()
        .Retrieve()
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .TextWatermarking()
        .PrepareRetrieve()?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationTextWatermarkingUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationTextWatermarkingUpdateRequest =
        serde_json::from_str(r#"{"enabled_model_ids":["fixture"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .TextWatermarking()
        .Update(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"enabled_model_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .TextWatermarking()
        .PrepareUpdate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"enabled_model_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"enabled_model_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageAudioSpeechesRoute() -> TestResult {
    let params: GenAdminOrganizationUsageAudioSpeechesRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .AudioSpeeches(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareAudioSpeeches(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageAudioTranscriptionsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageAudioTranscriptionsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .AudioTranscriptions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareAudioTranscriptions(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageCodeInterpreterSessionsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageCodeInterpreterSessionsRequest = serde_json::from_str(
        r#"{"start_time":1,"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"page":"fixture","project_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .CodeInterpreterSessions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(
            r#"[["start_time","1"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareCodeInterpreterSessions(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(
            r#"[["start_time","1"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(
            r#"[["start_time","1"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageCompletionsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageCompletionsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"api_source":"agents_api","batch":true,"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .Completions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/completions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["api_source","agents_api"],["batch","true"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareCompletions(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/completions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["api_source","agents_api"],["batch","true"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/completions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["api_source","agents_api"],["batch","true"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageCostsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageCostsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"api_source":"agents_api","bucket_width":"1d","end_time":1,"group_by":["project_id"],"limit":1,"line_items":["fixture"],"model_families":"fixture","page":"fixture","project_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client.Admin().Organization().Usage().Costs(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/costs",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["api_source","agents_api"],["bucket_width","1d"],["end_time","1"],["group_by","project_id"],["limit","1"],["line_items","fixture"],["model_families","fixture"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareCosts(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/costs",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["api_source","agents_api"],["bucket_width","1d"],["end_time","1"],["group_by","project_id"],["limit","1"],["line_items","fixture"],["model_families","fixture"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/costs",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["api_source","agents_api"],["bucket_width","1d"],["end_time","1"],["group_by","project_id"],["limit","1"],["line_items","fixture"],["model_families","fixture"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageDecisionsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageDecisionsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"batch":true,"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .Decisions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/decisions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["batch","true"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareDecisions(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/decisions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["batch","true"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/decisions",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["batch","true"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageEmbeddingsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageEmbeddingsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .Embeddings(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/embeddings",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareEmbeddings(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/embeddings",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/embeddings",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageFileSearchCallsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageFileSearchCallsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"],"vector_store_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .FileSearchCalls(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"],["vector_store_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareFileSearchCalls(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"],["vector_store_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"],["vector_store_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageImagesRoute() -> TestResult {
    let params: GenAdminOrganizationUsageImagesRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"sizes":["256x256"],"sources":["image.generation"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .Images(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/images",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["sizes","256x256"],["sources","image.generation"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareImages(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/images",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["sizes","256x256"],["sources","image.generation"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/images",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["sizes","256x256"],["sources","image.generation"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageModerationsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageModerationsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .Moderations(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareModerations(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageVectorStoresRoute() -> TestResult {
    let params: GenAdminOrganizationUsageVectorStoresRequest = serde_json::from_str(
        r#"{"start_time":1,"bucket_width":"1m","end_time":1,"group_by":["project_id"],"limit":1,"page":"fixture","project_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .VectorStores(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(
            r#"[["start_time","1"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareVectorStores(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(
            r#"[["start_time","1"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(
            r#"[["start_time","1"],["bucket_width","1m"],["end_time","1"],["group_by","project_id"],["limit","1"],["page","fixture"],["project_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsageWebSearchCallsRoute() -> TestResult {
    let params: GenAdminOrganizationUsageWebSearchCallsRequest = serde_json::from_str(
        r#"{"start_time":1,"api_key_ids":["fixture"],"bucket_width":"1m","context_levels":["low"],"end_time":1,"group_by":["project_id"],"limit":1,"models":["fixture"],"page":"fixture","project_ids":["fixture"],"user_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Usage()
        .WebSearchCalls(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["context_levels","low"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareWebSearchCalls(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["context_levels","low"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(
            r#"[["start_time","1"],["api_key_ids","fixture"],["bucket_width","1m"],["context_levels","low"],["end_time","1"],["group_by","project_id"],["limit","1"],["models","fixture"],["page","fixture"],["project_ids","fixture"],["user_ids","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.user.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Users()
        .Delete("fixture-user_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.user.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Users()
        .PrepareDelete("fixture-user_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersListRoute() -> TestResult {
    let params: GenAdminOrganizationUsersListRequest =
        serde_json::from_str(r#"{"after":"fixture","emails":["fixture"],"limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client.Admin().Organization().Users().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users",
        serde_json::from_str(r#"[["after","fixture"],["emails","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client.Admin().Organization().Users().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users",
        serde_json::from_str(r#"[["after","fixture"],["emails","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users",
        serde_json::from_str(r#"[["after","fixture"],["emails","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Users()
        .Retrieve("fixture-user_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Users()
        .PrepareRetrieve("fixture-user_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersRolesCreateRoute() -> TestResult {
    let params: GenAdminOrganizationUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"user.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .Create("fixture-user_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"object":"user.role","role":{"id":"fixture","description":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .PrepareCreate("fixture-user_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersRolesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .Delete("fixture-user_id/+", "fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .PrepareDelete("fixture-user_id/+", "fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersRolesListRoute() -> TestResult {
    let params: GenAdminOrganizationUsersRolesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .List("fixture-user_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .PrepareList("fixture-user_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B/roles",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersRolesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .Retrieve("fixture-user_id/+", "fixture-role_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .PrepareRetrieve("fixture-user_id/+", "fixture-role_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/fixture-user_id%2F%2B/roles/fixture-role_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationUsersUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationUsersUpdateRequest = serde_json::from_str(
        r#"{"developer_persona":"fixture","role":"fixture","role_id":"fixture","technical_level":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Users()
        .Update("fixture-user_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"fixture","role":"fixture","role_id":"fixture","technical_level":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Users()
        .PrepareUpdate("fixture-user_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"fixture","role":"fixture","role_id":"fixture","technical_level":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/fixture-user_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"fixture","role":"fixture","role_id":"fixture","technical_level":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksCreateRoute() -> TestResult {
    let params: GenAdminOrganizationWebhooksCreateRequest =
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"webhook_endpoint.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .Delete("fixture-webhook_endpoint_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"webhook_endpoint.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareDelete("fixture-webhook_endpoint_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksEventTypesListRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":["fixture"],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .EventTypes()
        .List()
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .EventTypes()
        .PrepareList()?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksListRoute() -> TestResult {
    let params: GenAdminOrganizationWebhooksListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .Retrieve("fixture-webhook_endpoint_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareRetrieve("fixture-webhook_endpoint_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksRotateSecretRoute() -> TestResult {
    let params: GenAdminOrganizationWebhooksRotateSecretRequest =
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .RotateSecret("fixture-webhook_endpoint_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareRotateSecret("fixture-webhook_endpoint_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksTestRoute() -> TestResult {
    let params: GenAdminOrganizationWebhooksTestRequest =
        serde_json::from_str(r#"{"event_type":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .Test("fixture-webhook_endpoint_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareTest("fixture-webhook_endpoint_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWebhooksUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationWebhooksUpdateRequest =
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .Webhooks()
        .Update("fixture-webhook_endpoint_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareUpdate("fixture-webhook_endpoint_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_types":["fixture"],"name":"fixture","url":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersCreateRoute() -> TestResult {
    let params: GenAdminOrganizationWorkloadIdentityProvidersCreateRequest = serde_json::from_str(
        r#"{"audience":"fixture","issuer":"fixture","name":"fixture","type":"oidc","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"description":"fixture","enabled":true,"verification":{"fixture":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audience":"fixture","issuer":"fixture","name":"fixture","type":"oidc","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"description":"fixture","enabled":true,"verification":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audience":"fixture","issuer":"fixture","name":"fixture","type":"oidc","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"description":"fixture","enabled":true,"verification":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audience":"fixture","issuer":"fixture","name":"fixture","type":"oidc","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"description":"fixture","enabled":true,"verification":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.workload_identity_provider.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Delete("fixture-workload_identity_provider_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.workload_identity_provider.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareDelete("fixture-workload_identity_provider_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRoute() -> TestResult
{
    let params: GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest =
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"project_id":"fixture","service_account_id":"fixture","description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Create("fixture-workload_identity_provider_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"project_id":"fixture","service_account_id":"fixture","description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareCreate("fixture-workload_identity_provider_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"project_id":"fixture","service_account_id":"fixture","description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"project_id":"fixture","service_account_id":"fixture","description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersFederationRulesDeleteRoute() -> TestResult
{
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"organization.workload_identity_federation_rule.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Delete(
            "fixture-workload_identity_provider_id/+",
            "fixture-workload_identity_federation_rule_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"organization.workload_identity_federation_rule.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareDelete(
            "fixture-workload_identity_provider_id/+",
            "fixture-workload_identity_federation_rule_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersFederationRulesListRoute() -> TestResult {
    let params: GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest =
        serde_json::from_str(
            r#"{"after":"fixture","limit":1,"order":"asc","service_account_id":"fixture"}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .List("fixture-workload_identity_provider_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["service_account_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareList("fixture-workload_identity_provider_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["service_account_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["service_account_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersFederationRulesRetrieveRoute() -> TestResult
{
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Retrieve(
            "fixture-workload_identity_provider_id/+",
            "fixture-workload_identity_federation_rule_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareRetrieve(
            "fixture-workload_identity_provider_id/+",
            "fixture-workload_identity_federation_rule_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRoute() -> TestResult
{
    let params: GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest =
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Update(
            "fixture-workload_identity_provider_id/+",
            "fixture-workload_identity_federation_rule_id/+",
            &params,
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareUpdate(
            "fixture-workload_identity_provider_id/+",
            "fixture-workload_identity_federation_rule_id/+",
            &params,
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B/federation_rules/fixture-workload_identity_federation_rule_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":"fixture"},"description":"fixture","enabled":true,"name":"fixture","permissions":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersListRoute() -> TestResult {
    let params: GenAdminOrganizationWorkloadIdentityProvidersListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Retrieve("fixture-workload_identity_provider_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareRetrieve("fixture-workload_identity_provider_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAdminOrganizationWorkloadIdentityProvidersUpdateRoute() -> TestResult {
    let params: GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest = serde_json::from_str(
        r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","verification":{"fixture":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let actual = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Update("fixture-workload_identity_provider_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","verification":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareUpdate("fixture-workload_identity_provider_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","verification":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/fixture-workload_identity_provider_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","description":"fixture","enabled":true,"issuer":"fixture","name":"fixture","verification":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}
