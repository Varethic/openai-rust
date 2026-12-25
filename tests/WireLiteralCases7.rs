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
async fn WireLiteralOrdinary0443A70FED53AF8E() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageAudioTranscriptionsRequest =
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
        .AudioTranscriptions(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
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
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary0CF934167C24BF5E() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaChatkitThreadsListRequest = serde_json::from_str(
        r#"{"after":"after","before":"before","limit":0,"order":"asc","user":"x"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"object":"chatkit.thread","status":{"type":"active"},"user":"fixture","title":"fixture"}],"has_more":true,"last_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Chatkit().Threads().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"],["user","x"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Chatkit().Threads().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Extra::GenBetaChatkitChatKitThread, true>,
    >("client.beta.chatkit.threads.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"],["user","x"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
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
            "client.beta.chatkit.threads.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaChatkitChatKitThread, true> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"],["user","x"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary160C98EFB063E705() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsVaultsCredentialsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"metadata":{"foo":"string"},"order":"asc","status":"active"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","auth":{"mcp_server_url":"fixture","type":"mcp_oauth","expires_at":"fixture","refresh":{"client_id":"fixture","token_endpoint":"fixture","token_endpoint_auth":{"type":"none"}}},"created_at":1,"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture","metadata":{"fixture":"fixture"}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .List("vault_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["metadata[foo]","string"],["order","asc"],["status","active"]]"#,
        )?,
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
        .PrepareList("vault_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Extra::GenBetaAgentsVaultsCredential, false>,
    >("client.beta.agents.vaults.credentials.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["metadata[foo]","string"],["order","asc"],["status","active"]]"#,
        )?,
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
            "client.beta.agents.vaults.credentials.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAgentsVaultsCredential, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["metadata[foo]","string"],["order","asc"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary1CFB07D4A3F1120D() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationAdminApiKeysCreateRequest =
        serde_json::from_str(r#"{"expires_in_seconds":2592000,"name":"New Admin Key"}"#)?;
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
        serde_json::from_str(r#"{"expires_in_seconds":2592000,"name":"New Admin Key"}"#)?,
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
        serde_json::from_str(r#"{"expires_in_seconds":2592000,"name":"New Admin Key"}"#)?,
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
        serde_json::from_str(r#"{"expires_in_seconds":2592000,"name":"New Admin Key"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary2878C5BC49464CCF() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsSessionsCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"id":"fixture","agent":{"id":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{},"type":"function","async":true}],"instructions":"fixture","name":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"type":"none"},"last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"request":{"arguments":{"fixture":true},"message":"fixture","server_label":"fixture","type":"mcp_tool_call","name":"fixture"},"request_id":"fixture","turn_id":"fixture","type":"mcp_approval_request"}],"spend_control":{"consumed":1,"limit":1},"status":"idle","vault_ids":["fixture"],"error":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Sessions().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().Sessions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentSession>(
        "client.beta.agents.sessions.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
            "client.beta.agents.sessions.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAgentSession = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary34A1089A70AA1530() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsInvocationsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","automation_id":"fixture","created_at":1,"object":"agent.automation.invocation","source":{"type":"manual"},"status":"queued","error":{"code":"fixture","message":"fixture"},"scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .List("automation_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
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
        .PrepareList("automation_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Extra::GenBetaAgentsAutomationsAutomationInvocation, false>,
    >(
        "client.beta.agents.automations.invocations.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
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
            "client.beta.agents.automations.invocations.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAgentsAutomationsAutomationInvocation, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id/invocations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary3874D624109348E5() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaChatkitSessionsCreateRequest = serde_json::from_str(
        r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1},"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"}}"#,
    )?;
    let response = r#"{"id":"fixture","chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","tracing":{"enabled":true},"state_variables":{"fixture":"fixture"},"version":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Chatkit().Sessions().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1},"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"}}"#,
        )?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Chatkit().Sessions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaChatkitChatSession>(
        "client.beta.chatkit.sessions.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1},"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"}}"#,
        )?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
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
            "client.beta.chatkit.sessions.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaChatkitChatSession = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1},"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"}}"#,
        )?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary4609DC171EDA69EB() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsSessionsSubagentsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","closed_at":1,"instructions":[{"text":"fixture","type":"output_text"}],"name":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .List("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenBetaSubagent, false>>(
        "client.beta.agents.sessions.subagents.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents",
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
            "client.beta.agents.sessions.subagents.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaSubagent, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary4E081544033F475C() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageModerationsRequest =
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
        .Moderations(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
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
        .PrepareModerations(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageModerationsResponse>(
        "client.admin.organization.usage.moderations",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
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
            "client.admin.organization.usage.moderations",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageModerationsResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary54D5D5D904F72BA3() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.cancel")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = r#"{"id":"fixture","created_at":1,"data_source":{"source":{"content":[{"item":{}}],"type":"file_content"},"type":"jsonl"},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture","metadata":{"fixture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Cancel("eval_id", "run_id").await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs/run_id/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().PrepareCancel("eval_id", "run_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenEvalsRunCancelResponse>(
        "client.evals.runs.cancel",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs/run_id/cancel",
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
            "client.evals.runs.cancel",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenEvalsRunCancelResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs/run_id/cancel",
        serde_json::from_str(r#"[]"#)?,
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
async fn WireLiteralOrdinary64E6570EC6C268AA() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenRealtimeClientSecretsCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"expires_at":1,"session":{"id":"fixture","object":"realtime.session","type":"realtime","audio":{"input":{"format":{},"noise_reduction":{},"transcription":{},"turn_detection":{"type":"server_vad"}},"output":{"format":{},"speed":0.5,"voice":"fixture"}},"expires_at":1,"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":1,"model":"fixture","output_modalities":["text"],"prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"fixture","name":"fixture","parameters":{"fixture":true},"type":"function"}],"tracing":"auto","truncation":"auto"},"value":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Realtime().ClientSecrets().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Realtime().ClientSecrets().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenRealtimeClientSecretCreateResponse>(
        "client.realtime.client_secrets.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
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
            "client.realtime.client_secrets.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenRealtimeClientSecretCreateResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary6A5162FA72C63CF8() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsHistoryStoresSessionsListRequest =
        serde_json::from_str(r#"{"limit":1,"page":"page"}"#)?;
    let response = r#"{"data":[{"id":"fixture","agent":{"id":"fixture","model":"fixture","multi_agent":{"enabled":true},"reasoning":{},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[],"instructions":"fixture","name":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"type":"none"},"last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"request":{"arguments":{"fixture":true},"message":"fixture","server_label":"fixture","type":"mcp_tool_call"},"request_id":"fixture","turn_id":"fixture","type":"mcp_approval_request"}],"spend_control":{"consumed":1,"limit":1},"status":"idle","vault_ids":["fixture"],"error":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}],"has_more":true,"next":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Sessions()
        .List("store_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/store_id/sessions",
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Sessions()
        .PrepareList("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedNextPage<Extra::GenBetaAgentSession, true>>(
        "client.beta.agents.history_stores.sessions.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/store_id/sessions",
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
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
            "client.beta.agents.history_stores.sessions.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedNextPage<Extra::GenBetaAgentSession, true> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/store_id/sessions",
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary750B097C7DC044CE() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenRealtimeTranslationsClientSecretsCreateRequest =
        serde_json::from_str(r#"{"session":{"model":"model"}}"#)?;
    let response = r#"{"expires_at":1,"session":{"id":"fixture","audio":{"input":{"noise_reduction":{"type":"near_field"},"transcription":{"model":"fixture"}},"output":{"language":"fixture"}},"expires_at":1,"model":"fixture","type":"translation"},"value":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"session":{"model":"model"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse,
    >(
        "client.realtime.translations.client_secrets.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"session":{"model":"model"}}"#)?,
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
            "client.realtime.translations.client_secrets.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"session":{"model":"model"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary7DED55C7F085B39A() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsersRolesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"updated_at":1}],"has_more":true,"next":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .List("user_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/user_id/roles",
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
        .Users()
        .Roles()
        .PrepareList("user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedNextPage<Admin::GenAdminOrganizationUsersRoleListResponse, false>,
    >("client.admin.organization.users.roles.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/user_id/roles",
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
            "client.admin.organization.users.roles.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationUsersRoleListResponse, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/user_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary8A64B8300767B12B() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenRealtimeTranslationsClientSecretsCreateRequest = serde_json::from_str(
        r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"model":"model"}},"output":{"language":"language"}},"model":"model"}}"#,
    )?;
    let response = r#"{"expires_at":1,"session":{"id":"fixture","audio":{"input":{"noise_reduction":{"type":"near_field"},"transcription":{"model":"fixture"}},"output":{"language":"fixture"}},"expires_at":1,"model":"fixture","type":"translation"},"value":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"model":"model"}},"output":{"language":"language"}},"model":"model"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse,
    >(
        "client.realtime.translations.client_secrets.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"model":"model"}},"output":{"language":"language"}},"model":"model"}}"#,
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
            "client.realtime.translations.client_secrets.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"model":"model"}},"output":{"language":"language"}},"model":"model"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary97191BDA0F94DF68() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsEnvironmentsCreateRequest =
        serde_json::from_str(r#"{"environment":{"type":"openai_hosted"}}"#)?;
    let response = r#"{"id":"fixture","files":[{"id":"fixture","file_id":"fixture","path":"fixture","size_bytes":1,"type":"file_id"}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"description":"fixture","name":"fixture","skill_id":"fixture","type":"skill_reference","version":"fixture"}],"status":"pending","type":"openai_hosted"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"environment":{"type":"openai_hosted"}}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsEnvironmentInfo>(
        "client.beta.agents.environments.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"environment":{"type":"openai_hosted"}}"#)?,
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
            "client.beta.agents.environments.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAgentsEnvironmentInfo = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"environment":{"type":"openai_hosted"}}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryA04F7AD58B6D6CB1() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.steps.retrieve")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsStepsRetrieveRequest = serde_json::from_str(
        r#"{"include":["step_details.tool_calls[*].file_search.results[*].content"]}"#,
    )?;
    let response = r#"{"id":"fixture","assistant_id":"fixture","created_at":1,"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"message_creation":{"message_id":"fixture"},"type":"message_creation"},"thread_id":"fixture","type":"message_creation","cancelled_at":1,"completed_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"fixture"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Steps()
        .Retrieve("thread_id", "run_id", "step_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().Runs().Steps().PrepareRetrieve(
        "thread_id",
        "run_id",
        "step_id",
        &params,
    )?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRunsRunStep>(
        "client.beta.threads.runs.steps.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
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
            "client.beta.threads.runs.steps.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaThreadsRunsRunStep = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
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
async fn WireLiteralOrdinaryA363CA7C6A290179() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.list")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"model":"fixture","object":"assistant","tools":[{"type":"code_interpreter"}],"description":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","response_format":"auto","temperature":0.5,"tool_resources":{"code_interpreter":{},"file_search":{}},"top_p":0.5}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Assistants().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenBetaAssistant, false>>(
        "client.beta.assistants.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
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
            "client.beta.assistants.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAssistant, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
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
async fn WireLiteralOrdinaryB2DF205B3F7F9BAF() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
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
            r#"{"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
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
            r#"{"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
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
            r#"{"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryBD9BD7B50E6DDF1D() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenDecisionsCreateRequest = serde_json::from_str(
        r#"{"input":"string","model":"model","questions":[{"instructions":"string","type":"predicate"}]}"#,
    )?;
    let response = r#"{"answers":[{"probability":0.5,"type":"predicate","name":"fixture"}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Decisions().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"input":"string","model":"model","questions":[{"instructions":"string","type":"predicate"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Decisions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Indexed::GenDecision>("client.decisions.create", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"input":"string","model":"model","questions":[{"instructions":"string","type":"predicate"}]}"#,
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
            "client.decisions.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenDecision = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"input":"string","model":"model","questions":[{"instructions":"string","type":"predicate"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC5629CADECB98B09() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenBetaResponsesCancelRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"id":"fixture","created_at":0.5,"model":"gpt-6-astra","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Responses()
        .Cancel("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareCancel("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaResponse>(
        "client.beta.responses.cancel",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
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
            "client.beta.responses.cancel",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenBetaBetaResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC7E2F6A9D38CDF00() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationExternalStorageListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"account_id":"fixture","bucket":"fixture","external_id":"fixture","region":"fixture","role_arn":"fixture","type":"aws"},"status":"pending"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .List(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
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
        .ExternalStorage()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Admin::GenAdminOrganizationExternalStorageConfiguration, false>,
    >(
        "client.admin.organization.external_storage.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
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
            "client.admin.organization.external_storage.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalStorageConfiguration, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryCE63C447A7CDC181() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenBetaResponsesRetrieveRequest = serde_json::from_str(
        r#"{"include":["file_search_call.results"],"include_obfuscation":true,"openai-beta":["responses_multi_agent=v1"],"starting_after":0,"stream":false}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":0.5,"model":"gpt-6-astra","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Responses()
        .Retrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(
            r#"[["beta","true"],["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareRetrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaResponse>(
        "client.beta.responses.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(
            r#"[["beta","true"],["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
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
            "client.beta.responses.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenBetaBetaResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(
            r#"[["beta","true"],["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryD72D673BDC1C041D() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest =
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"},"project_id":"x","service_account_id":"x"}"#,
        )?;
    let response = r#"{"id":"fixture","attribute_matchers":{"fixture":"fixture"},"created_at":1,"enabled":true,"object":"organization.workload_identity_federation_rule","permissions":{"type":"service_account_default"},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture","description":"fixture","name":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Create("x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"},"project_id":"x","service_account_id":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareCreate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
    >(
        "client.admin.organization.workload_identity_providers.federation_rules.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"},"project_id":"x","service_account_id":"x"}"#,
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
            "client.admin.organization.workload_identity_providers.federation_rules.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"},"project_id":"x","service_account_id":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryDFBEADB02C74DBFF() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsRequest =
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
        .CodeInterpreterSessions(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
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
        .PrepareCodeInterpreterSessions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        Admin::GenAdminOrganizationUsageCodeInterpreterSessionsResponse,
    >(
        "client.admin.organization.usage.code_interpreter_sessions",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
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
            "client.admin.organization.usage.code_interpreter_sessions",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryE6924EAC3286186C() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.completions.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenCompletionsCreateRequest =
        serde_json::from_str(r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test."}"#)?;
    let response = r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"text":"fixture","logprobs":{"text_offset":[],"token_logprobs":[],"tokens":[],"top_logprobs":[]}}],"created":1,"model":"fixture","object":"text_completion","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Completions().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test."}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Completions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenCompletion>(
        "client.completions.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test."}"#)?,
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
            "client.completions.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenCompletion = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test."}"#)?,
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
async fn WireLiteralOrdinaryEBECEF454FD4EF5B() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesCreateRequest =
        serde_json::from_str(r#"{}"#)?;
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
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate>(
        "client.beta.agents.environments.templates.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
            "client.beta.agents.environments.templates.create",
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
        "POST",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryF90A4464D87C6088() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsHistoryStoresSessionsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","agent":{"id":"fixture","model":"fixture","multi_agent":{"enabled":true},"reasoning":{},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[],"instructions":"fixture","name":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"type":"none"},"last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"request":{"arguments":{"fixture":true},"message":"fixture","server_label":"fixture","type":"mcp_tool_call"},"request_id":"fixture","turn_id":"fixture","type":"mcp_approval_request"}],"spend_control":{"consumed":1,"limit":1},"status":"idle","vault_ids":["fixture"],"error":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}],"has_more":true,"next":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Sessions()
        .List("store_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/store_id/sessions",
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
        .HistoryStores()
        .Sessions()
        .PrepareList("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedNextPage<Extra::GenBetaAgentSession, true>>(
        "client.beta.agents.history_stores.sessions.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/store_id/sessions",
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
            "client.beta.agents.history_stores.sessions.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedNextPage<Extra::GenBetaAgentSession, true> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/store_id/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict16892BCF3D870B30() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.create",
    )
    .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningCheckpointsPermissionsCreateRequest =
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"object":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .Create("ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .PrepareCreate("ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedList<StrictStable::GenFineTuningCheckpointsPermissionCreateResponse>,
    >(
        "client.fine_tuning.checkpoints.permissions.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?,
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
            "client.fine_tuning.checkpoints.permissions.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedList<StrictStable::GenFineTuningCheckpointsPermissionCreateResponse> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?,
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
async fn WireLiteralStrict3030E6C5479B659E() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenVectorStoresFileBatchesListFilesRequest = serde_json::from_str(
        r#"{"after":"after","before":"before","filter":"in_progress","limit":0,"order":"asc"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","last_error":{"code":"server_error","message":"fixture"},"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .ListFiles("vector_store_id", "batch_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["filter","in_progress"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareListFiles("vector_store_id", "batch_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<StrictStable::GenVectorStoresVectorStoreFile, false>,
    >("client.vector_stores.file_batches.list_files", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["filter","in_progress"],["limit","0"],["order","asc"]]"#,
        )?,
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
            "client.vector_stores.file_batches.list_files",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<StrictStable::GenVectorStoresVectorStoreFile, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["filter","in_progress"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict5CCCFC8943465BCA() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenResponsesCreateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":0.5,"model":"fixture","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.StrictStable().Responses().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.StrictStable().Responses().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenResponsesResponse>(
        "client.responses.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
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
            "client.responses.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenResponsesResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict8F6B6252A1B8F305() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenVectorStoresFileBatchesListFilesRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","last_error":{"code":"server_error","message":"fixture"},"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .ListFiles("vector_store_id", "batch_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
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
        .FileBatches()
        .PrepareListFiles("vector_store_id", "batch_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<StrictStable::GenVectorStoresVectorStoreFile, false>,
    >("client.vector_stores.file_batches.list_files", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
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
            "client.vector_stores.file_batches.list_files",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<StrictStable::GenVectorStoresVectorStoreFile, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrictD4C5EFDFC18A0E8C() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","created_at":0.5,"model":"fixture","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .Responses()
        .Cancel("resp_677efb5139a88190b512bc3fef8e535d")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .Responses()
        .PrepareCancel("resp_677efb5139a88190b512bc3fef8e535d")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenResponsesResponse>(
        "client.responses.cancel",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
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
            "client.responses.cancel",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenResponsesResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
