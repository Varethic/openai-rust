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
async fn WireLiteralOrdinary0333B8945369B8B0() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaChatkitThreadsListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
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
        serde_json::from_str(r#"[]"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary0B254F67302E71F4() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenDecisionsCreateRequest = serde_json::from_str(
        r#"{"input":"string","model":"model","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"questions":[{"instructions":"string","name":"name","type":"predicate"}],"safety_identifier":"safety_identifier"}"#,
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
            r#"{"input":"string","model":"model","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"questions":[{"instructions":"string","name":"name","type":"predicate"}],"safety_identifier":"safety_identifier"}"#,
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
            r#"{"input":"string","model":"model","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"questions":[{"instructions":"string","name":"name","type":"predicate"}],"safety_identifier":"safety_identifier"}"#,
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
            r#"{"input":"string","model":"model","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"questions":[{"instructions":"string","name":"name","type":"predicate"}],"safety_identifier":"safety_identifier"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary139CFEDD758F3BBF() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationCertificatesActivateRequest =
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
        .Activate(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/activate",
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
        .PrepareActivate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedList<Admin::GenAdminOrganizationCertificateActivateResponse>,
    >(
        "client.admin.organization.certificates.activate",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/activate",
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
            "client.admin.organization.certificates.activate",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedList<Admin::GenAdminOrganizationCertificateActivateResponse> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary198BF6AEAA304DA1() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.submit_tool_outputs")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsSubmitToolOutputsRequest = serde_json::from_str(
        r#"{"stream":false,"tool_outputs":[{"output":"output","tool_call_id":"tool_call_id"}]}"#,
    )?;
    let response = r#"{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .SubmitToolOutputs("thread_id", "run_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"tool_outputs":[{"output":"output","tool_call_id":"tool_call_id"}]}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan =
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareSubmitToolOutputs("thread_id", "run_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRun>(
        "client.beta.threads.runs.submit_tool_outputs",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"tool_outputs":[{"output":"output","tool_call_id":"tool_call_id"}]}"#,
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
            "client.beta.threads.runs.submit_tool_outputs",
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
        "/v1/threads/thread_id/runs/run_id/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"tool_outputs":[{"output":"output","tool_call_id":"tool_call_id"}]}"#,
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
async fn WireLiteralOrdinary24E8A6ED6BEF9609() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsSessionsUpdateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
    )?;
    let response = r#"{"id":"fixture","agent":{"id":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{},"type":"function","async":true}],"instructions":"fixture","name":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"type":"none"},"last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"request":{"arguments":{"fixture":true},"message":"fixture","server_label":"fixture","type":"mcp_tool_call","name":"fixture"},"request_id":"fixture","turn_id":"fixture","type":"mcp_approval_request"}],"spend_control":{"consumed":1,"limit":1},"status":"idle","vault_ids":["fixture"],"error":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Update("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .PrepareUpdate("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentSession>(
        "client.beta.agents.sessions.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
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
            "client.beta.agents.sessions.update",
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
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary310208CC26020D5A() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest =
        serde_json::from_str(r#"{"after":"x","limit":1,"order":"asc","service_account_id":"x"}"#)?;
    let response = r#"{"data":[{"id":"fixture","attribute_matchers":{"fixture":"fixture"},"created_at":1,"enabled":true,"object":"organization.workload_identity_federation_rule","permissions":{"type":"service_account_default"},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture","description":"fixture","name":"fixture"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .List("x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(
            r#"[["after","x"],["limit","1"],["order","asc"],["service_account_id","x"]]"#,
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
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareList("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule, false>,
    >(
        "client.admin.organization.workload_identity_providers.federation_rules.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(
            r#"[["after","x"],["limit","1"],["order","asc"],["service_account_id","x"]]"#,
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
            "client.admin.organization.workload_identity_providers.federation_rules.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
        false,
    > = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(
            r#"[["after","x"],["limit","1"],["order","asc"],["service_account_id","x"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary370CABD10160DCA4() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"order":"asc","session_id":"session_id"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"created_by":{"type":"developer"},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"environment":{"type":"none"},"input":[],"metadata":{},"type":"new_session","vault_ids":[],"agent":{"model":"fixture","multi_agent":{"enabled":true},"reasoning":{},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[]},"agent_id":"fixture"},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Automations().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["session_id","session_id"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().Automations().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenAutomationRootUnion, false>>(
        "client.beta.agents.automations.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["session_id","session_id"]]"#,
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
            "client.beta.agents.automations.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenAutomationRootUnion, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["session_id","session_id"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary3EC88E39D83ADF35() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","closed_at":1,"instructions":[{"text":"fixture","type":"output_text"}],"name":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Retrieve("session_id", "subagent_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id",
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
        .Sessions()
        .Subagents()
        .PrepareRetrieve("session_id", "subagent_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaSubagent>(
        "client.beta.agents.sessions.subagents.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id",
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
            "client.beta.agents.sessions.subagents.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaSubagent = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary4A4110B43DB7A0CF() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesCreateRequest = serde_json::from_str(
        r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
    )?;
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
        serde_json::from_str(
            r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
        )?,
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
        serde_json::from_str(
            r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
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
        serde_json::from_str(
            r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary5239F0408BE8A853() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersCreateRequest =
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","type":"oidc","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?;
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
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","type":"oidc","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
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
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","type":"oidc","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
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
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","type":"oidc","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary5FB30430ACE55F21() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsUsersRolesListRequest =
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
        .Users()
        .Roles()
        .List("project_id", "user_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles",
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
        .Users()
        .Roles()
        .PrepareList("project_id", "user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedNextPage<Admin::GenAdminOrganizationProjectsUsersRoleListResponse, false>,
    >(
        "client.admin.organization.projects.users.roles.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles",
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
            "client.admin.organization.projects.users.roles.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsUsersRoleListResponse, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary691878EC9A505226() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    let response = r#"{"id":"fixture","condition":{"status_class":"all","threshold":0.5,"type":"error_rate","window_seconds":1,"status_codes":[1]},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Update("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"expected_version":1}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareUpdate("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationHealthHealthAlertRule>(
        "client.admin.organization.projects.health.alert_rules.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"expected_version":1}"#)?,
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
            "client.admin.organization.projects.health.alert_rules.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"expected_version":1}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary737040418029F281() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","attribute_matchers":{"fixture":"fixture"},"created_at":1,"enabled":true,"object":"organization.workload_identity_federation_rule","permissions":{"type":"service_account_default"},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture","description":"fixture","name":"fixture"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .List("x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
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
        .FederationRules()
        .PrepareList("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule, false>,
    >(
        "client.admin.organization.workload_identity_providers.federation_rules.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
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
            "client.admin.organization.workload_identity_providers.federation_rules.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
        false,
    > = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary7846472C6E6F4D74() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .List("thread_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareList("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenBetaThreadsRun, false>>(
        "client.beta.threads.runs.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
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
            "client.beta.threads.runs.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaThreadsRun, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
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
async fn WireLiteralOrdinary86C3BCDD945953C9() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response = r#"{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"id":"fixture","name":"fixture","role":"fixture"}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Retrieve("user_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/user_id",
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
        .Users()
        .PrepareRetrieve("user_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationOrganizationUser>(
        "client.admin.organization.users.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/user_id",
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
            "client.admin.organization.users.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationOrganizationUser = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary931D351FE97825AC() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsListRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .List("thread_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareList("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenBetaThreadsRun, false>>(
        "client.beta.threads.runs.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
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
            "client.beta.threads.runs.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaThreadsRun, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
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
async fn WireLiteralOrdinary9D269D445DF95C9B() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsSessionsTracesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"object":"agent.session.trace","otlp":{"fixture":{"fixture":true}},"session_id":"fixture"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Traces()
        .List("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/traces",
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
        .Sessions()
        .Traces()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Extra::GenBetaAgentsSessionsSessionTrace, false>,
    >("client.beta.agents.sessions.traces.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/traces",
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
            "client.beta.agents.sessions.traces.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsSessionTrace, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/traces",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryA20852C7EEE04498() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.update")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"id":"fixture","created_at":1,"model":"fixture","object":"assistant","tools":[{"type":"code_interpreter"}],"description":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","response_format":"auto","temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Assistants()
        .Update("assistant_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Assistants()
        .PrepareUpdate("assistant_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAssistant>(
        "client.beta.assistants.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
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
            "client.beta.assistants.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAssistant = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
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
async fn WireLiteralOrdinaryAC7A849E87FAE21C() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.retrieve")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = r#"{"id":"fixture","content":[{"image_file":{"file_id":"fixture","detail":"auto"},"type":"image_file"}],"created_at":1,"object":"thread.message","role":"user","status":"in_progress","thread_id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"type":"code_interpreter"}]}],"completed_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"fixture"},"run_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .Retrieve("thread_id", "message_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages/message_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareRetrieve("thread_id", "message_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsMessage>(
        "client.beta.threads.messages.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages/message_id",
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
            "client.beta.threads.messages.retrieve",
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
        "GET",
        "/v1/threads/thread_id/messages/message_id",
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
async fn WireLiteralOrdinaryB9A82E0AAEC469A6() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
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
        .Update("x", "x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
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
        .FederationRules()
        .PrepareUpdate("x", "x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
    >(
        "client.admin.organization.workload_identity_providers.federation_rules.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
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
            "client.admin.organization.workload_identity_providers.federation_rules.update",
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
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC2DC818553DAB581() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","created_at":1,"object":"chatkit.thread","status":{"type":"active"},"user":"fixture","title":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Chatkit()
        .Threads()
        .Retrieve("cthr_123")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Chatkit()
        .Threads()
        .PrepareRetrieve("cthr_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaChatkitChatKitThread>(
        "client.beta.chatkit.threads.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123",
        serde_json::from_str(r#"[]"#)?,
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
            "client.beta.chatkit.threads.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaChatkitChatKitThread = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC688C5ABDE169A83() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response = r#"{"id":"fixture","condition":{"status_class":"all","threshold":0.5,"type":"error_rate","window_seconds":1,"status_codes":[1]},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Retrieve("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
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
        .Health()
        .AlertRules()
        .PrepareRetrieve("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationHealthHealthAlertRule>(
        "client.admin.organization.projects.health.alert_rules.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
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
            "client.admin.organization.projects.health.alert_rules.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryCC31CEE356CA2A08() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageWebSearchCallsRequest = serde_json::from_str(
        r#"{"api_key_ids":["string"],"bucket_width":"1m","context_levels":["low"],"end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"start_time":0,"user_ids":["string"]}"#,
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
        .WebSearchCalls(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["context_levels","low"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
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
        .PrepareWebSearchCalls(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageWebSearchCallsResponse>(
            "client.admin.organization.usage.web_search_calls",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["context_levels","low"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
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
            "client.admin.organization.usage.web_search_calls",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageWebSearchCallsResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["context_levels","low"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryD2146B9A32821371() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsEnvironmentsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"order":"asc","type":"openai_hosted"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","files":[{"id":"fixture","file_id":"fixture","path":"fixture","size_bytes":1,"type":"file_id"}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"description":"fixture","name":"fixture","skill_id":"fixture","type":"skill_reference","version":"fixture"}],"status":"pending","type":"openai_hosted"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Environments().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["type","openai_hosted"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().Environments().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Extra::GenBetaAgentsEnvironmentInfo, false>,
    >("client.beta.agents.environments.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["type","openai_hosted"]]"#,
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
            "client.beta.agents.environments.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentInfo, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["type","openai_hosted"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryDE029DADF3231691() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsersListRequest =
        serde_json::from_str(r#"{"after":"after","emails":["string"],"limit":0}"#)?;
    let response = r#"{"data":[{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}],"has_more":true,"last_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Admin().Organization().Users().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users",
        serde_json::from_str(r#"[["after","after"],["emails","string"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Admin().Organization().Users().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Admin::GenAdminOrganizationOrganizationUser, true>,
    >("client.admin.organization.users.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users",
        serde_json::from_str(r#"[["after","after"],["emails","string"],["limit","0"]]"#)?,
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
            "client.admin.organization.users.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationUser, true> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/users",
        serde_json::from_str(r#"[["after","after"],["emails","string"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryE4CD6D20C3088A0C() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.update")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsUpdateRequest = serde_json::from_str(
        r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-5","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"model":"fixture","object":"assistant","tools":[{"type":"code_interpreter"}],"description":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","response_format":"auto","temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Assistants()
        .Update("assistant_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-5","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Assistants()
        .PrepareUpdate("assistant_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAssistant>(
        "client.beta.assistants.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-5","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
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
            "client.beta.assistants.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Extra::GenBetaAssistant = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-5","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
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
async fn WireLiteralOrdinaryEA5432B7192E0980() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenBetaResponsesCancelRequest =
        serde_json::from_str(r#"{"openai-beta":["responses_multi_agent=v1"]}"#)?;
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
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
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
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryF1EE73AB12090C3E() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsersUpdateRequest = serde_json::from_str(
        r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
    )?;
    let response = r#"{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{"id":"fixture","name":"fixture","role":"fixture"}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Update("user_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Users()
        .PrepareUpdate("user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationOrganizationUser>(
        "client.admin.organization.users.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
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
            "client.admin.organization.users.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationOrganizationUser = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryFFC843D5CE723B70() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response = r#"{"id":"fixture","alert_rule_id":"fixture","created_at":1,"dimensions":{"model":"fixture","project_id":"fixture","service_tier":"fixture","http_status":1,"observability_tag":"fixture"},"measurement":{"error_count":1,"request_count":1,"threshold":0.5,"type":"error_rate","value":0.5},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1},"group_by":["fixture"]}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Health()
        .Alerts()
        .Retrieve("alert_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alerts/alert_id",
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
        .Alerts()
        .PrepareRetrieve("alert_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationHealthHealthAlert>(
        "client.admin.organization.health.alerts.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alerts/alert_id",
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
            "client.admin.organization.health.alerts.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationHealthHealthAlert = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict266212E2601B8C80() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenChatCompletionsCreateRequest = serde_json::from_str(
        r#"{"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"description":"description","name":"name","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"messages":[{"content":"Say hello in one sentence.","name":"name","role":"user"}],"metadata":{"foo":"string"},"modalities":["text"],"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"service_tier":"auto","stop":"\n","store":true,"stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"description":"description","name":"name","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
    )?;
    let response = r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"message":{"role":"assistant","content":"fixture","refusal":"fixture","annotations":[],"audio":{"id":"fixture","data":"fixture","expires_at":1,"transcript":"fixture"},"function_call":{"arguments":"fixture","name":"fixture"},"tool_calls":[]},"logprobs":{"content":[],"refusal":[]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"fixture"},"moderation":{"input":{"model":"fixture","results":[{"categories":{},"category_applied_input_types":{},"category_scores":{},"flagged":true,"model":"fixture","type":"moderation_result"}],"type":"moderation_results"},"output":{"model":"fixture","results":[{"categories":{},"category_applied_input_types":{},"category_scores":{},"flagged":true,"model":"fixture","type":"moderation_result"}],"type":"moderation_results"}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"description":"description","name":"name","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"messages":[{"content":"Say hello in one sentence.","name":"name","role":"user"}],"metadata":{"foo":"string"},"modalities":["text"],"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"service_tier":"auto","stop":"\n","store":true,"stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"description":"description","name":"name","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenChatChatCompletion>(
        "client.chat.completions.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"description":"description","name":"name","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"messages":[{"content":"Say hello in one sentence.","name":"name","role":"user"}],"metadata":{"foo":"string"},"modalities":["text"],"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"service_tier":"auto","stop":"\n","store":true,"stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"description":"description","name":"name","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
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
            "client.chat.completions.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenChatChatCompletion = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"description":"description","name":"name","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"messages":[{"content":"Say hello in one sentence.","name":"name","role":"user"}],"metadata":{"foo":"string"},"modalities":["text"],"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"service_tier":"auto","stop":"\n","store":true,"stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"description":"description","name":"name","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict49D7F0C5E51E3FA4() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"data":[{"text":"fixture","type":"fixture"}],"object":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Content("vs_abc123", "file-abc123")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123/content",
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
        .PrepareContent("vs_abc123", "file-abc123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedList<StrictStable::GenVectorStoresFileContentResponse>,
    >("client.vector_stores.files.content", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123/content",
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
            "client.vector_stores.files.content",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedList<StrictStable::GenVectorStoresFileContentResponse> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123/content",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict7D3B8528F418B03E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.pause")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = r#"{"id":"fixture","created_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","training_file":"fixture","error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"trained_tokens":1,"validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":[]}}],"metadata":{"fixture":"fixture"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}}}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Pause("ft-AF1WoRqd3aJAHsqc9NY7iL8F")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PreparePause("ft-AF1WoRqd3aJAHsqc9NY7iL8F")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenFineTuningFineTuningJob>(
        "client.fine_tuning.jobs.pause",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/pause",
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
            "client.fine_tuning.jobs.pause",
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/pause",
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
async fn WireLiteralStrictB348E05574A62815() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsCreateRequest = serde_json::from_str(
        r#"{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"entity":"entity","name":"name","project":"my-wandb-project","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"type":"supervised"},"model":"gpt-4.1-mini-2025-04-14","seed":42,"suffix":"x","training_file":"file-abc123","validation_file":"file-abc123"}"#,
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
            r#"{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"entity":"entity","name":"name","project":"my-wandb-project","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"type":"supervised"},"model":"gpt-4.1-mini-2025-04-14","seed":42,"suffix":"x","training_file":"file-abc123","validation_file":"file-abc123"}"#,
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
            r#"{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"entity":"entity","name":"name","project":"my-wandb-project","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"type":"supervised"},"model":"gpt-4.1-mini-2025-04-14","seed":42,"suffix":"x","training_file":"file-abc123","validation_file":"file-abc123"}"#,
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
            r#"{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"entity":"entity","name":"name","project":"my-wandb-project","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"type":"supervised"},"model":"gpt-4.1-mini-2025-04-14","seed":42,"suffix":"x","training_file":"file-abc123","validation_file":"file-abc123"}"#,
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
async fn WireLiteralStrictECA11AD9FDE43F57() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenResponsesCompactRequest =
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?;
    let response = r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.StrictStable().Responses().Compact(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.StrictStable().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenResponsesCompactedResponse>(
        "client.responses.compact",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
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
            "client.responses.compact",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenResponsesCompactedResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
