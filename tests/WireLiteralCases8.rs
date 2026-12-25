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
async fn WireLiteralOrdinary059B7BFCCFE96E46() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsSessionsCreateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"agent":{"compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"id":"id","instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream":false,"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
    )?;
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
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"id":"id","instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream":false,"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
        )?,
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
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"id":"id","instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream":false,"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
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
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"id":"id","instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream":false,"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary0DF18DEC2BD69D3B() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenRealtimeClientSecretsCreateRequest = serde_json::from_str(
        r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0,"type":"server_vad"}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto","type":"realtime"}}"#,
    )?;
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
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0,"type":"server_vad"}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto","type":"realtime"}}"#,
        )?,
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
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0,"type":"server_vad"}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto","type":"realtime"}}"#,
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
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0,"type":"server_vad"}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto","type":"realtime"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary175B946EA7FA757A() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsEnvironmentsCreateRequest = serde_json::from_str(
        r#"{"environment":{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}],"type":"openai_hosted"},"idempotency_key":"x","vault_ids":["string"]}"#,
    )?;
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
        serde_json::from_str(
            r#"{"environment":{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}],"type":"openai_hosted"},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#""x""#)?),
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
        serde_json::from_str(
            r#"{"environment":{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}],"type":"openai_hosted"},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#""x""#)?),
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
        serde_json::from_str(
            r#"{"environment":{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}],"type":"openai_hosted"},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#""x""#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary1D647D59AC9DBDCC() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationHealthAlertRulesCreateRequest = serde_json::from_str(
        r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
    )?;
    let response = r#"{"id":"fixture","condition":{"status_class":"all","threshold":0.5,"type":"error_rate","window_seconds":1,"status_codes":[1]},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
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
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationHealthHealthAlertRule>(
        "client.admin.organization.health.alert_rules.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
            "client.admin.organization.health.alert_rules.create",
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
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary288D9C8728304B77() -> TestResult {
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
    let params: Extra::GenBetaThreadsMessagesCreateRequest = serde_json::from_str(
        r#"{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}"#,
    )?;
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
        serde_json::from_str(
            r#"{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}"#,
        )?,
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
        serde_json::from_str(
            r#"{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}"#,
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
        serde_json::from_str(
            r#"{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}"#,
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
async fn WireLiteralOrdinary35659728F3E47B91() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsMessagesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[{"image_file":{"file_id":"fixture"},"type":"image_file"}],"created_at":1,"object":"thread.message","role":"user","status":"in_progress","thread_id":"fixture","assistant_id":"fixture","attachments":[{}],"completed_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"fixture"},"run_id":"fixture"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .List("thread_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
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
        .PrepareList("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenBetaThreadsMessage, false>>(
        "client.beta.threads.messages.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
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
            "client.beta.threads.messages.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaThreadsMessage, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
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
async fn WireLiteralOrdinary39B9071E8CC1B86B() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsRunsCreateRequest = serde_json::from_str(
        r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"}}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"data_source":{"source":{"content":[{"item":{}}],"type":"file_content"},"type":"jsonl"},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture","metadata":{"fixture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Create("eval_id", &params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().PrepareCreate("eval_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenEvalsRunCreateResponse>(
        "client.evals.runs.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"}}"#,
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
            "client.evals.runs.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenEvalsRunCreateResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"}}"#,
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
async fn WireLiteralOrdinary46BE0A87C40C81FD() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response = r#"{"id":"fixture","name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"updated_at":1}"#;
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
        .Retrieve("project_id", "group_id", "role_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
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
        .Groups()
        .Roles()
        .PrepareRetrieve("project_id", "group_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationProjectsGroupsRoleRetrieveResponse>(
            "client.admin.organization.projects.groups.roles.retrieve",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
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
            "client.admin.organization.projects.groups.roles.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationProjectsGroupsRoleRetrieveResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary4ED08C1CD87E041A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":0,"order":"asc","order_by":"created_at"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"data_source_config":{"schema":{},"type":"custom"},"name":"fixture","object":"eval","testing_criteria":[{"input":[],"labels":[],"model":"fixture","name":"fixture","passing_labels":[],"type":"label_model"}],"metadata":{"fixture":"fixture"}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["order_by","created_at"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Indexed::GenEvalListResponse, false>>(
        "client.evals.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["order_by","created_at"]]"#,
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
            "client.evals.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Indexed::GenEvalListResponse, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["order_by","created_at"]]"#,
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
async fn WireLiteralOrdinary589BFE10C74219F6() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenConversationsCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response =
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Conversations().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Conversations().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenConversationsConversation>(
        "client.conversations.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations",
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
            "client.conversations.create",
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
        "POST",
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary64F27F6AD0919816() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesCreateRequest =
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?;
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
        .Create("x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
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
        .PrepareCreate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationHealthHealthAlertRule>(
        "client.admin.organization.projects.health.alert_rules.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
            "client.admin.organization.projects.health.alert_rules.create",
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
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary6A7B2E941E88FC8A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.completions.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenCompletionsCreateRequest = serde_json::from_str(
        r#"{"best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"model":"gpt-3.5-turbo-instruct","n":1,"presence_penalty":-2,"prompt":"This is a test.","seed":0,"stop":"\n","stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
    )?;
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
        serde_json::from_str(
            r#"{"best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"model":"gpt-3.5-turbo-instruct","n":1,"presence_penalty":-2,"prompt":"This is a test.","seed":0,"stop":"\n","stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
        )?,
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
        serde_json::from_str(
            r#"{"best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"model":"gpt-3.5-turbo-instruct","n":1,"presence_penalty":-2,"prompt":"This is a test.","seed":0,"stop":"\n","stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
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
        serde_json::from_str(
            r#"{"best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"model":"gpt-3.5-turbo-instruct","n":1,"presence_penalty":-2,"prompt":"This is a test.","seed":0,"stop":"\n","stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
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
async fn WireLiteralOrdinary751E5E7B60F9CEC3() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsCertificatesActivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    let response = r#"{"data":[{"id":"fixture","active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"object":"organization.project.certificate","name":"fixture"}],"object":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .Activate("project_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/activate",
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
        .Projects()
        .Certificates()
        .PrepareActivate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedList<Admin::GenAdminOrganizationProjectsCertificateActivateResponse>,
    >(
        "client.admin.organization.projects.certificates.activate",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/activate",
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
            "client.admin.organization.projects.certificates.activate",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedList<Admin::GenAdminOrganizationProjectsCertificateActivateResponse> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary7EA3ABBEECF269E0() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.cancel")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = r#"{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Cancel("thread_id", "run_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id/cancel",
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
        .PrepareCancel("thread_id", "run_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRun>(
        "client.beta.threads.runs.cancel",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id/cancel",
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
            "client.beta.threads.runs.cancel",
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
        "/v1/threads/thread_id/runs/run_id/cancel",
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
async fn WireLiteralOrdinary8A97FB9FB4D03ACF() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response =
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Conversations().Retrieve("conv_123").await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Conversations().PrepareRetrieve("conv_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenConversationsConversation>(
        "client.conversations.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123",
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
            "client.conversations.retrieve",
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
        "GET",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary993B3E17BF39503E() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Indexed::GenBetaResponsesCreateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"openai-beta":["responses_multi_agent=v1"],"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":0.5,"model":"gpt-6-astra","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Responses().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Responses().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaResponse>(
        "client.beta.responses.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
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
            "client.beta.responses.create",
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
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"compact_threshold":1000,"type":"compaction"}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","name":"name","output_schema":{"foo":"bar"},"parameters":{"foo":"bar"},"strict":true,"type":"function"}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryA0AE1C1BBCF42FBE() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageCostsRequest = serde_json::from_str(
        r#"{"api_key_ids":["string"],"api_source":"agents_api","bucket_width":"1d","end_time":1796342400,"group_by":["project_id"],"limit":0,"line_items":["string"],"model_families":"x","page":"page","project_ids":["string"],"start_time":1796256000}"#,
    )?;
    let response = r#"{"data":[{"end_time":1,"object":"bucket","results":[{"input_tokens":1,"num_model_requests":1,"object":"organization.usage.completions.result","output_tokens":1}],"start_time":1}],"has_more":true,"object":"page","next_page":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Admin().Organization().Usage().Costs(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/costs",
        serde_json::from_str(
            r#"[["start_time","1796256000"],["api_key_ids","string"],["api_source","agents_api"],["bucket_width","1d"],["end_time","1796342400"],["group_by","project_id"],["limit","0"],["line_items","string"],["model_families","x"],["page","page"],["project_ids","string"]]"#,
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
        .PrepareCosts(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageCostsResponse>(
        "client.admin.organization.usage.costs",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/costs",
        serde_json::from_str(
            r#"[["start_time","1796256000"],["api_key_ids","string"],["api_source","agents_api"],["bucket_width","1d"],["end_time","1796342400"],["group_by","project_id"],["limit","0"],["line_items","string"],["model_families","x"],["page","page"],["project_ids","string"]]"#,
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
            "client.admin.organization.usage.costs",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageCostsResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/costs",
        serde_json::from_str(
            r#"[["start_time","1796256000"],["api_key_ids","string"],["api_source","agents_api"],["bucket_width","1d"],["end_time","1796342400"],["group_by","project_id"],["limit","0"],["line_items","string"],["model_families","x"],["page","page"],["project_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryA55D3921593D8863() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationExternalStorageCreateRequest = serde_json::from_str(
        r#"{"project_id":"proj_123","provider":{"bucket":"bucket","role_arn":"role_arn","type":"aws"}}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"geography":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"account_id":"fixture","bucket":"fixture","external_id":"fixture","region":"fixture","role_arn":"fixture","type":"aws"},"status":"pending"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .Create(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"project_id":"proj_123","provider":{"bucket":"bucket","role_arn":"role_arn","type":"aws"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationExternalStorageConfiguration>(
            "client.admin.organization.external_storage.create",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"project_id":"proj_123","provider":{"bucket":"bucket","role_arn":"role_arn","type":"aws"}}"#,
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
            "client.admin.organization.external_storage.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationExternalStorageConfiguration =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"project_id":"proj_123","provider":{"bucket":"bucket","role_arn":"role_arn","type":"aws"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryB5B588F26766AF2D() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsVaultsCredentialsUpdateRequest = serde_json::from_str(
        r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"client_secret":"client_secret","type":"client_secret_basic"}},"type":"mcp_oauth"},"metadata":{"environment":"staging"}}"#,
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
        .Update("vault_id", "credential_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"client_secret":"client_secret","type":"client_secret_basic"}},"type":"mcp_oauth"},"metadata":{"environment":"staging"}}"#,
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
        .PrepareUpdate("vault_id", "credential_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsVaultsCredential>(
        "client.beta.agents.vaults.credentials.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"client_secret":"client_secret","type":"client_secret_basic"}},"type":"mcp_oauth"},"metadata":{"environment":"staging"}}"#,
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
            "client.beta.agents.vaults.credentials.update",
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
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"client_secret":"client_secret","type":"client_secret_basic"}},"type":"mcp_oauth"},"metadata":{"environment":"staging"}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryBFD197678BCAF590() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC58EA05F9F41A97A() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsUpdateRequest = serde_json::from_str(
        r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"agent_id":"agent_id","environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"metadata":{"foo":"string"},"type":"new_session","vault_ids":["string"]},"timezone":"x"}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"created_by":{"type":"developer"},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"environment":{"type":"none"},"input":[{"content":[],"role":"user","type":"message"}],"metadata":{"fixture":"fixture"},"type":"new_session","vault_ids":["fixture"],"agent":{"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{},"type":"function"}],"instructions":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"agent_id":"fixture"},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Update("automation_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"agent_id":"agent_id","environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"metadata":{"foo":"string"},"type":"new_session","vault_ids":["string"]},"timezone":"x"}"#,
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
        .PrepareUpdate("automation_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenAutomationRootUnion>(
        "client.beta.agents.automations.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"agent_id":"agent_id","environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"metadata":{"foo":"string"},"type":"new_session","vault_ids":["string"]},"timezone":"x"}"#,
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
            "client.beta.agents.automations.update",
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
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]},"agent_id":"agent_id","environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"metadata":{"foo":"string"},"type":"new_session","vault_ids":["string"]},"timezone":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC97EBDCB95927E25() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsInvocationsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryCE67BB86DB1A7B9E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"id":"fixture","created_at":1,"data_source_config":{"schema":{"fixture":{"fixture":true}},"type":"custom"},"name":"fixture","object":"eval","testing_criteria":[{"input":[{"content":"fixture","role":"user"}],"labels":["fixture"],"model":"fixture","name":"fixture","passing_labels":["fixture"],"type":"label_model"}],"metadata":{"fixture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Update("eval_id", &params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareUpdate("eval_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Indexed::GenEvalUpdateResponse>(
        "client.evals.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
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
            "client.evals.update",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenEvalUpdateResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
async fn WireLiteralOrdinaryD762CD867F6CD774() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let response = r#"{"id":"fixture","name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"updated_at":1}"#;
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
        .Retrieve("project_id", "user_id", "role_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles/role_id",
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
        .Users()
        .Roles()
        .PrepareRetrieve("project_id", "user_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationProjectsUsersRoleRetrieveResponse>(
            "client.admin.organization.projects.users.roles.retrieve",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles/role_id",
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
            "client.admin.organization.projects.users.roles.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationProjectsUsersRoleRetrieveResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryDFC5B913F0924FB0() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageAudioSpeechesRequest = serde_json::from_str(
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
        .AudioSpeeches(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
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
        .PrepareAudioSpeeches(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageAudioSpeechesResponse>(
            "client.admin.organization.usage.audio_speeches",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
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
            "client.admin.organization.usage.audio_speeches",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageAudioSpeechesResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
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
async fn WireLiteralOrdinaryE787B5DE1459892C() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsSessionsSubagentsListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryEC5E3D3A0004B150() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsVaultsCredentialsListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryF95EB480B2C2E8BB() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationHealthAlertRulesUpdateRequest = serde_json::from_str(
        r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"expected_version":1,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
    )?;
    let response = r#"{"id":"fixture","condition":{"status_class":"all","threshold":0.5,"type":"error_rate","window_seconds":1,"status_codes":[1]},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Update("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"expected_version":1,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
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
        .PrepareUpdate("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationHealthHealthAlertRule>(
        "client.admin.organization.health.alert_rules.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"expected_version":1,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
            "client.admin.organization.health.alert_rules.update",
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
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"status_class":"all","status_codes":[0],"threshold":0,"type":"error_rate","window_seconds":300},"enabled":true,"expected_version":1,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict1877819A41458C2A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.cancel")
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
        .Cancel("ft-AF1WoRqd3aJAHsqc9NY7iL8F")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/cancel",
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
        .PrepareCancel("ft-AF1WoRqd3aJAHsqc9NY7iL8F")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenFineTuningFineTuningJob>(
        "client.fine_tuning.jobs.cancel",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/cancel",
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
            "client.fine_tuning.jobs.cancel",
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/cancel",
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
async fn WireLiteralStrict31EE4F1FF1330B54() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenVectorStoresFilesUpdateRequest =
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?;
    let response = r#"{"id":"fixture","created_at":1,"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","last_error":{"code":"server_error","message":"fixture"},"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Update("vs_abc123", "file-abc123", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.StrictStable().VectorStores().Files().PrepareUpdate(
        "vs_abc123",
        "file-abc123",
        &params,
    )?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenVectorStoresVectorStoreFile>(
        "client.vector_stores.files.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?,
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
            "client.vector_stores.files.update",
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
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict5E65D4190C69BF02() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenVectorStoresFilesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","created_at":1,"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","last_error":{"code":"server_error","message":"fixture"},"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .List("vector_store_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/files",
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
        .PrepareList("vector_store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<StrictStable::GenVectorStoresVectorStoreFile, false>,
    >("client.vector_stores.files.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/files",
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
            "client.vector_stores.files.list",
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
        "/v1/vector_stores/vector_store_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict9673BD88B5EF1B49() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenResponsesCreateRequest = serde_json::from_str(
        r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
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
            r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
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
            r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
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
            r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrictDAE637E981864C1A() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.fine_tuning.alpha.graders.validate")
            .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningAlphaGradersValidateRequest = serde_json::from_str(
        r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
    )?;
    let response = r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .Validate(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .PrepareValidate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        StrictStable::GenFineTuningAlphaGraderValidateResponse,
    >("client.fine_tuning.alpha.graders.validate", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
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
            "client.fine_tuning.alpha.graders.validate",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: StrictStable::GenFineTuningAlphaGraderValidateResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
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
