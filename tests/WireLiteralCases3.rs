#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{CheckDecoded, CheckPinnedWire, Mock, TestResult};
use openai::AdminResources as Admin;
use openai::ExtraResources as Extra;
use openai::IndexedResources as Indexed;
use openai::StrictStableResources as StrictStable;
use openai::WireContract::{
    ParseBoundedWireJson, RouteWireLocation, ValidateRawRouteResponse, ValidateRouteWire,
    WireValidation, WireValidationLimits,
};
use openai::{IndexedList, IndexedNextPage, IndexedPage};
#[tokio::test]
async fn WireLiteralOrdinary01A005F78BD250E8() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response =
        r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .Retrieve("project_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .PrepareRetrieve("project_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationProjectsProjectServiceTierSettings>(
            "client.admin.organization.projects.service_tier_settings.retrieve",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.projects.service_tier_settings.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationProjectsProjectServiceTierSettings =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary0ABE9A0F66DE8715() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenBetaResponsesCompactRequest = serde_json::from_str(
        r#"{"image":{"context_compression":"auto"},"input":"string","instructions":"instructions","model":"gpt-6.3-astra","openai-beta":["responses_multi_agent=v1"],"previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","service_tier":"auto","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}]}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Responses().Compact(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"image":{"context_compression":"auto"},"input":"string","instructions":"instructions","model":"gpt-6.3-astra","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","service_tier":"auto","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}]}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaCompactedResponse>(
        "client.beta.responses.compact",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"image":{"context_compression":"auto"},"input":"string","instructions":"instructions","model":"gpt-6.3-astra","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","service_tier":"auto","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}]}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.responses.compact",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenBetaBetaCompactedResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"image":{"context_compression":"auto"},"input":"string","instructions":"instructions","model":"gpt-6.3-astra","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","service_tier":"auto","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}]}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary125A9843DB89B6A9() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsMessagesCreateRequest =
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?;
    let response = r#"{"id":"fixture","content":[{"image_file":{"file_id":"fixture","detail":"auto"},"type":"image_file"}],"created_at":1,"object":"thread.message","role":"user","status":"in_progress","thread_id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"type":"code_interpreter"}]}],"completed_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"fixture"},"run_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .Create("thread_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareCreate("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsMessage>(
        "client.beta.threads.messages.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.threads.messages.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaThreadsMessage = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary19661B46DF231D71() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationHealthAlertRulesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","condition":{"status_class":"all","threshold":0.5,"type":"error_rate","window_seconds":1,"status_codes":[]},"created_at":1,"enabled":true,"filters":{"models":[],"observability_tags":[],"project_ids":[],"service_tiers":[]},"name":"fixture","notifications":{"email":{"addresses":[],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":true,"next":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .List(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedNextPage<Admin::GenAdminOrganizationHealthHealthAlertRule, true>,
    >(
        "client.admin.organization.health.alert_rules.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.health.alert_rules.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationHealthHealthAlertRule, true> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary245F85FC6A7DD634() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationAdminApiKeysCreateRequest =
        serde_json::from_str(r#"{"name":"New Admin Key"}"#)?;
    let response = r#"{"id":"fixture","created_at":1,"object":"organization.admin_api_key","owner":{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture","value":"fixture","expires_at":1,"last_used_at":1,"name":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"New Admin Key"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationAdminAPIKeyCreateResponse>(
        "client.admin.organization.admin_api_keys.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"New Admin Key"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.admin_api_keys.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationAdminAPIKeyCreateResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"New Admin Key"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary2ECE94EFF61B1214() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsVaultsCredentialsCreateRequest = serde_json::from_str(
        r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","mcp_server_url":"mcp_server_url","refresh":{"client_id":"client_id","refresh_token":"refresh_token","resource":"resource","scope":"scope","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"}},"type":"mcp_oauth"},"metadata":{"foo":"string"},"name":"x"}"#,
    )?;
    let response = r#"{"id":"fixture","auth":{"mcp_server_url":"fixture","type":"mcp_oauth","expires_at":"fixture","refresh":{"client_id":"fixture","token_endpoint":"fixture","token_endpoint_auth":{"type":"none"},"resource":"fixture","scope":"fixture"}},"created_at":1,"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture","metadata":{"fixture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Create("vault_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","mcp_server_url":"mcp_server_url","refresh":{"client_id":"client_id","refresh_token":"refresh_token","resource":"resource","scope":"scope","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"}},"type":"mcp_oauth"},"metadata":{"foo":"string"},"name":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareCreate("vault_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsVaultsCredential>(
        "client.beta.agents.vaults.credentials.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","mcp_server_url":"mcp_server_url","refresh":{"client_id":"client_id","refresh_token":"refresh_token","resource":"resource","scope":"scope","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"}},"type":"mcp_oauth"},"metadata":{"foo":"string"},"name":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.vaults.credentials.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAgentsVaultsCredential = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","mcp_server_url":"mcp_server_url","refresh":{"client_id":"client_id","refresh_token":"refresh_token","resource":"resource","scope":"scope","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"}},"type":"mcp_oauth"},"metadata":{"foo":"string"},"name":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary36EAE1B375699B98() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response = r#"{"id":"fixture","name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"updated_at":1}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .Retrieve("group_id", "role_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareRetrieve("group_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationGroupsRoleRetrieveResponse>(
            "client.admin.organization.groups.roles.retrieve",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.groups.roles.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationGroupsRoleRetrieveResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary3D02B8FEB2E9A88C() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Update("thread_id", "run_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareUpdate("thread_id", "run_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRun>(
        "client.beta.threads.runs.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.threads.runs.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaThreadsRun = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary48FD3FFEF5529C85() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageVectorStoresRequest = serde_json::from_str(
        r#"{"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"page":"page","project_ids":["string"],"start_time":0}"#,
    )?;
    let response = r#"{"data":[{"end_time":1,"object":"bucket","results":[{"input_tokens":1,"num_model_requests":1,"object":"organization.usage.completions.result","output_tokens":1}],"start_time":1}],"has_more":true,"object":"page","next_page":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .VectorStores(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(
            r#"[["start_time","0"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareVectorStores(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageVectorStoresResponse>(
        "client.admin.organization.usage.vector_stores",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(
            r#"[["start_time","0"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.usage.vector_stores",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageVectorStoresResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(
            r#"[["start_time","0"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary5055AA365CDA8A7A() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"type":"discovery","discovery_url":"fixture"},"description":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Update("x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareUpdate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationWorkloadIdentityProvider>(
        "client.admin.organization.workload_identity_providers.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.workload_identity_providers.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary5D68F113F1FEAC0D() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageImagesRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = r#"{"data":[{"end_time":1,"object":"bucket","results":[{"input_tokens":1,"num_model_requests":1,"object":"organization.usage.completions.result","output_tokens":1}],"start_time":1}],"has_more":true,"object":"page","next_page":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .Images(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/images",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareImages(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageImagesResponse>(
        "client.admin.organization.usage.images",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/images",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.usage.images",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageImagesResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/images",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary68E0E480D82E37B5() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{},"type":"function"}],"updated_at":1,"instructions":"fixture","name":"fixture","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenBetaAgent, false>>(
        "client.beta.agents.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAgent, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary722288FFAD266019() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"type":"discovery","discovery_url":"fixture"},"description":"fixture"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .List(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvider, false>,
    >(
        "client.admin.organization.workload_identity_providers.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.workload_identity_providers.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvider, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary77AF633263CEA765() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsMessagesUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?;
    let response = r#"{"id":"fixture","content":[{"image_file":{"file_id":"fixture","detail":"auto"},"type":"image_file"}],"created_at":1,"object":"thread.message","role":"user","status":"in_progress","thread_id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"type":"code_interpreter"}]}],"completed_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"fixture"},"run_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .Update("thread_id", "message_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages/message_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan =
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareUpdate("thread_id", "message_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsMessage>(
        "client.beta.threads.messages.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages/message_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.threads.messages.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaThreadsMessage = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages/message_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary822BA647C659F6D2() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersCreateRequest =
        serde_json::from_str(r#"{"audience":"x","issuer":"x","name":"x","type":"oidc"}"#)?;
    let response = r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"type":"discovery","discovery_url":"fixture"},"description":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"audience":"x","issuer":"x","name":"x","type":"oidc"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationWorkloadIdentityProvider>(
        "client.admin.organization.workload_identity_providers.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"audience":"x","issuer":"x","name":"x","type":"oidc"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.workload_identity_providers.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"audience":"x","issuer":"x","name":"x","type":"oidc"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary930BD74035437F79() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","automation_id":"fixture","created_at":1,"object":"agent.automation.invocation","source":{"type":"manual"},"status":"queued","error":{"code":"fixture","message":"fixture"},"scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .Create("automation_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/invocations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareCreate("automation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsAutomationsAutomationInvocation>(
        "client.beta.agents.automations.invocations.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/invocations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.automations.invocations.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAgentsAutomationsAutomationInvocation =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/invocations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary9B8BF71E3A31CADD() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response = r#"{"id":"fixture","attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"enabled":true,"issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"type":"discovery","discovery_url":"fixture"},"description":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Retrieve("x")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareRetrieve("x")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationWorkloadIdentityProvider>(
        "client.admin.organization.workload_identity_providers.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.workload_identity_providers.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryA1E32CC1B26251DC() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsRunsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc","status":"queued"}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"data_source":{"source":{"content":[],"type":"file_content"},"type":"jsonl"},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture","metadata":{"fixture":"fixture"}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().List("eval_id", &params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["status","queued"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().PrepareList("eval_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Indexed::GenEvalsRunListResponse, false>>(
        "client.evals.runs.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["status","queued"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.evals.runs.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Indexed::GenEvalsRunListResponse, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["status","queued"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryA781C4765EED0BA7() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageAudioTranscriptionsRequest = serde_json::from_str(
        r#"{"api_key_ids":["string"],"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"start_time":0,"user_ids":["string"]}"#,
    )?;
    let response = r#"{"data":[{"end_time":1,"object":"bucket","results":[{"input_tokens":1,"num_model_requests":1,"object":"organization.usage.completions.result","output_tokens":1}],"start_time":1}],"has_more":true,"object":"page","next_page":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .AudioTranscriptions(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareAudioTranscriptions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageAudioTranscriptionsResponse>(
            "client.admin.organization.usage.audio_transcriptions",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.usage.audio_transcriptions",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageAudioTranscriptionsResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryB84BBA8238B54FDF() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","auth":{"mcp_server_url":"fixture","type":"mcp_oauth","expires_at":"fixture","refresh":{"client_id":"fixture","token_endpoint":"fixture","token_endpoint_auth":{"type":"none"},"resource":"fixture","scope":"fixture"}},"created_at":1,"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture","metadata":{"fixture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Retrieve("vault_id", "credential_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareRetrieve("vault_id", "credential_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsVaultsCredential>(
        "client.beta.agents.vaults.credentials.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.vaults.credentials.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAgentsVaultsCredential = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC2D69A97C0C6CAD3() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"file_id":"fixture","path":"fixture","type":"file_id"}],"network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"skill_id":"fixture","type":"skill_reference","version":"fixture"}],"updated_at":1,"name":"fixture","desktop":{"enabled":true}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Retrieve("environment_template_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareRetrieve("environment_template_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate>(
        "client.beta.agents.environments.templates.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.environments.templates.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC6060D9FEFE7F31A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?;
    let response = r#"{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Update("thread_id", "run_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareUpdate("thread_id", "run_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRun>(
        "client.beta.threads.runs.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.threads.runs.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaThreadsRun = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryCBC189FE92EA1331() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create_and_run")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsCreateAndRunRequest = serde_json::from_str(
        r#"{"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"response_format":"auto","stream":false,"temperature":1,"thread":{"messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
    )?;
    let response = r#"{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().CreateAndRun(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"response_format":"auto","stream":false,"temperature":1,"thread":{"messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().PrepareCreateAndRun(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRun>(
        "client.beta.threads.create_and_run",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"response_format":"auto","stream":false,"temperature":1,"thread":{"messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.threads.create_and_run",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaThreadsRun = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"response_format":"auto","stream":false,"temperature":1,"thread":{"messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryD09F2E2B83D6D043() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","async":true}],"updated_at":1,"instructions":"fixture","name":"fixture","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Retrieve("agent_id").await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().PrepareRetrieve("agent_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgent>(
        "client.beta.agents.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAgent = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryDCBFA1EB4532D205() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"created_by":{"type":"developer"},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"environment":{"type":"none"},"input":[{"content":[],"role":"user","type":"message"}],"metadata":{"fixture":"fixture"},"type":"new_session","vault_ids":["fixture"],"agent":{"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{},"type":"function"}],"instructions":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"agent_id":"fixture"},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Automations().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenAutomationRootUnion>(
        "client.beta.agents.automations.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.automations.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenAutomationRootUnion = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryE4741C11E6A3DB59() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"updated_at":1}],"has_more":true,"next":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .List("project_id", "group_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareList("project_id", "group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedNextPage<Admin::GenAdminOrganizationProjectsGroupsRoleListResponse, false>,
    >(
        "client.admin.organization.projects.groups.roles.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.projects.groups.roles.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsGroupsRoleListResponse, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryE86AE4E25879B595() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenBetaResponsesCompactRequest =
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?;
    let response = r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Responses().Compact(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaCompactedResponse>(
        "client.beta.responses.compact",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.responses.compact",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenBetaBetaCompactedResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryEF857CF72C90DB1A() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationCertificatesDeactivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    let response = r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"object":"organization.certificate","name":"fixture"}],"object":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Deactivate(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareDeactivate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedList<Admin::GenAdminOrganizationCertificateDeactivateResponse>,
    >(
        "client.admin.organization.certificates.deactivate",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.admin.organization.certificates.deactivate",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedList<Admin::GenAdminOrganizationCertificateDeactivateResponse> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryFEB626C82F9A2D6B() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response =
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Conversations()
        .Items()
        .Delete("conv_123", "msg_abc")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareDelete("conv_123", "msg_abc")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenConversationsConversation>(
        "client.conversations.items.delete",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.conversations.items.delete",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenConversationsConversation = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict2397D435B495A28C() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenVectorStoresFilesCreateRequest =
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?;
    let response = r#"{"id":"fixture","created_at":1,"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","last_error":{"code":"server_error","message":"fixture"},"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Create("vs_abc123", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareCreate("vs_abc123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenVectorStoresVectorStoreFile>(
        "client.vector_stores.files.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.vector_stores.files.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenVectorStoresVectorStoreFile = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict3DB6A4FA4282EDF0() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","training_file":"fixture","error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"trained_tokens":1,"validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":[]}}],"metadata":{"fixture":"fixture"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}}}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenFineTuningFineTuningJob>(
        "client.fine_tuning.jobs.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.fine_tuning.jobs.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenFineTuningFineTuningJob = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict6FB71578C38118AB() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","created_at":1,"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","last_error":{"code":"server_error","message":"fixture"},"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Retrieve("vs_abc123", "file-abc123")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareRetrieve("vs_abc123", "file-abc123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenVectorStoresVectorStoreFile>(
        "client.vector_stores.files.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.vector_stores.files.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenVectorStoresVectorStoreFile = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrictB2F19054D5972679() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenChatCompletionsMessagesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = r#"{"data":[{"role":"assistant","id":"fixture","content":"fixture","refusal":"fixture","annotations":[{"type":"url_citation","url_citation":{"end_index":1,"start_index":1,"title":"fixture","url":"fixture"}}],"audio":{"id":"fixture","data":"fixture","expires_at":1,"transcript":"fixture"},"function_call":{"arguments":"fixture","name":"fixture"},"tool_calls":[{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}],"content_parts":[{"text":"fixture","type":"text"}]}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .Messages()
        .List("completion_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id/messages",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .Messages()
        .PrepareList("completion_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<StrictStable::GenChatChatCompletionStoreMessage, false>,
    >("client.chat.completions.messages.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id/messages",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.chat.completions.messages.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<StrictStable::GenChatChatCompletionStoreMessage, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id/messages",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrictE918D87390525B78() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenVectorStoresFilesCreateRequest = serde_json::from_str(
        r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_id":"file_id"}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","last_error":{"code":"server_error","message":"fixture"},"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Create("vs_abc123", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_id":"file_id"}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareCreate("vs_abc123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenVectorStoresVectorStoreFile>(
        "client.vector_stores.files.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_id":"file_id"}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.vector_stores.files.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenVectorStoresVectorStoreFile = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_id":"file_id"}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
