#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::AdminResources as Admin;
use openai::ExtraResources as Extra;
use openai::IndexedResources as Indexed;
use openai::{IndexedNextPage, IndexedPage};
use serde_json::Value;
#[tokio::test]
async fn PinnedOrdinary00DE235E5C2FED9B() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRolesUpdateRequest = serde_json::from_str(
        r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .Update("project_id", "role_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareUpdate("project_id", "role_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationRole = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationRole =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary023B9712E3564C6F() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"project.group.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Delete("project_id", "group_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.group.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .PrepareDelete("project_id", "group_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsGroupDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.group.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsGroupDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.group.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0333B8945369B8B0() -> TestResult {
    let params: Extra::GenBetaChatkitThreadsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Chatkit().Threads().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Chatkit().Threads().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaChatkitChatKitThread, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaChatkitChatKitThread, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary048B9A1109FE7045() -> TestResult {
    let params: Admin::GenAdminOrganizationAdminApiKeysListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationAdminAPIKey, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationAdminAPIKey, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary059B7BFCCFE96E46() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsCreateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"agent":{"id":"id","compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream":false,"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Sessions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"access_programs":{"cyber":"standard"},"agent":{"id":"id","compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Sessions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentSession = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"access_programs":{"cyber":"standard"},"agent":{"id":"id","compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentSession =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"access_programs":{"cyber":"standard"},"agent":{"id":"id","compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}],"updated_at":0},"agent_id":"agent_123","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"Hello","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary084DDBD5EF6875A9() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendAlertsCreateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0A523A2B71557B3A() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsUpdateRequest =
        serde_json::from_str(r#"{"name":"x"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","is_scim_managed":true,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Update("group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareUpdate("group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupUpdateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationGroupUpdateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0B11AC5319AE4FB8() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectUser, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectUser, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0CF934167C24BF5E() -> TestResult {
    let params: Extra::GenBetaChatkitThreadsListRequest = serde_json::from_str(
        r#"{"after":"after","before":"before","limit":0,"order":"asc","user":"x"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Chatkit().Threads().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Chatkit().Threads().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaChatkitChatKitThread, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaChatkitChatKitThread, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary108C9E60705C5DC7() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.retrieve")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Retrieve("thread_id", "run_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id",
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
        .PrepareRetrieve("thread_id", "run_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsRun = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsRun =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id",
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
async fn PinnedOrdinary131FAD4D3A7CFA80() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Containers().Delete("container_id").await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/container_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Containers().PrepareDelete("container_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/container_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/container_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary148DA7B810D62640() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .List("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareList("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationHealthHealthAlertRule, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationHealthHealthAlertRule, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary16C2F81104843004() -> TestResult {
    let params: Extra::GenSkillsVersionsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Skills()
        .Versions()
        .List("skill_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Skills()
        .Versions()
        .PrepareList("skill_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenSkillsSkillVersion, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenSkillsSkillVersion, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary18B56659504BB877() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Retrieve("automation_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareRetrieve("automation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenAutomationRootUnion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenAutomationRootUnion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1AB9AD83F6582ED3() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsOutcomeEvaluationsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .List("session_id", "outcome_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .PrepareList("session_id", "outcome_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsOutcomeEvaluation, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsOutcomeEvaluation, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1C7E6B754E97BDD9() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Realtime().Calls().Hangup("call_id").await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Realtime().Calls().PrepareHangup("call_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1D647D59AC9DBDCC() -> TestResult {
    let params: Admin::GenAdminOrganizationHealthAlertRulesCreateRequest = serde_json::from_str(
        r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1E531A3411D93176() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Vaults().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Vaults().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsVault, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsVault, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1FB50896377B246C() -> TestResult {
    let params: Extra::GenSkillsVersionsListRequest =
        serde_json::from_str(r#"{"after":"skillver_123","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Skills()
        .Versions()
        .List("skill_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions",
        serde_json::from_str(r#"[["after","skillver_123"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Skills()
        .Versions()
        .PrepareList("skill_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenSkillsSkillVersion, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions",
        serde_json::from_str(r#"[["after","skillver_123"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenSkillsSkillVersion, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions",
        serde_json::from_str(r#"[["after","skillver_123"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2142ACC0111C033B() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksRotateSecretRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .RotateSecret("whe_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareRotateSecret("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEndpointWithSecret = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEndpointWithSecret =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary225D40FFC6E405AD() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .List("session_id", "subagent_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .PrepareList("session_id", "subagent_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsTurn, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsTurn, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary245F85FC6A7DD634() -> TestResult {
    let params: Admin::GenAdminOrganizationAdminApiKeysCreateRequest =
        serde_json::from_str(r#"{"name":"New Admin Key"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"fixture":true},"redacted_value":"fixture","value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"fixture":true},"redacted_value":"fixture","value":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationAdminAPIKeyCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"fixture":true},"redacted_value":"fixture","value":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationAdminAPIKeyCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"fixture":true},"redacted_value":"fixture","value":"fixture"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary25727C08D453E3FC() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsTracesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","object":"agent.session.trace","otlp":{"fixture":{"fixture":true}},"session_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Traces()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"agent.session.trace","otlp":{"fixture":{"fixture":true}},"session_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/traces",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Traces()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsSessionTrace, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"agent.session.trace","otlp":{"fixture":{"fixture":true}},"session_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/traces",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsSessionTrace, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"agent.session.trace","otlp":{"fixture":{"fixture":true}},"session_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/traces",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2824BD6E4BDAB166() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .Delete("user_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .PrepareDelete("user_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsersRoleDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsersRoleDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2C64CA6DF680A1CB() -> TestResult {
    let params: Extra::GenLiveCreateRequest = serde_json::from_str(
        r#"{"session":{"model":"gpt-live-1.2"},"transport":{"sdp":"x","type":"webrtc"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Live().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"gpt-live-1.2"},"transport":{"sdp":"x","type":"webrtc"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Live().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenLiveLiveCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"gpt-live-1.2"},"transport":{"sdp":"x","type":"webrtc"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenLiveLiveCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"gpt-live-1.2"},"transport":{"sdp":"x","type":"webrtc"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2D7DDE3BA99FDCE1() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationCertificateListResponse, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationCertificateListResponse, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2E44BA9225799D77() -> TestResult {
    let params: Admin::GenAdminOrganizationRolesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client.Admin().Organization().Roles().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client.Admin().Organization().Roles().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary30D00AD9A9EF5AC7() -> TestResult {
    let params: Admin::GenAdminOrganizationHealthAlertRulesDeleteRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"health.alert_rule.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .Delete("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"health.alert_rule.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareDelete("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationHealthDeletedHealthAlertRule = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"health.alert_rule.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationHealthDeletedHealthAlertRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"health.alert_rule.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary331DBBD988B84E93() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesCreateRequest =
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Create("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareCreate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3628CB0C724982A3() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProject, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProject, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary370CABD10160DCA4() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"order":"asc","session_id":"session_id"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Automations().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Automations().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenAutomationRootUnion, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenAutomationRootUnion, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary3808575427661F26() -> TestResult {
    let params: Extra::GenContainersFilesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Containers()
        .Files()
        .List("container_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Containers()
        .Files()
        .PrepareList("container_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenContainersFileListResponse, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenContainersFileListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary39B9071E8CC1B86B() -> TestResult {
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
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Create("eval_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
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
    let decoded: Indexed::GenEvalsRunCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalsRunCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary3BDEDE78279C25B4() -> TestResult {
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
    let params: Extra::GenBetaThreadsRunsSubmitToolOutputsRequest =
        serde_json::from_str(r#"{"tool_outputs":[{}]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .SubmitToolOutputs("thread_id", "run_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"tool_outputs":[{}]}"#)?,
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
    let decoded: Extra::GenBetaThreadsRun = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"tool_outputs":[{}]}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsRun =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs/run_id/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"tool_outputs":[{}]}"#)?,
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
async fn PinnedOrdinary3EC88E39D83ADF35() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Retrieve("session_id", "subagent_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .PrepareRetrieve("session_id", "subagent_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaSubagent = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaSubagent =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
async fn PinnedOrdinary410F6E69B9FBB157() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"entity_identifier":"fixture","id":"fixture","notice":{"type":"warning"},"object":"safety.case","reason":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Safety().Cases().Retrieve("id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"entity_identifier":"fixture","id":"fixture","notice":{"type":"warning"},"object":"safety.case","reason":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/cases/id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Safety().Cases().PrepareRetrieve("id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenSafetySafetyCase = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"entity_identifier":"fixture","id":"fixture","notice":{"type":"warning"},"object":"safety.case","reason":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/cases/id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenSafetySafetyCase =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"entity_identifier":"fixture","id":"fixture","notice":{"type":"warning"},"object":"safety.case","reason":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/cases/id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4513F942AF2A05D5() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThread = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThread =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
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
async fn PinnedOrdinary470704A16BDC1EAC() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.spend_alert.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .Delete("alert_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareDelete("alert_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendAlertDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendAlertDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary483D58E3CCAB40FE() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsUsersListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .List("group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .PrepareList("group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroupsOrganizationGroupUser, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroupsOrganizationGroupUser, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4A4110B43DB7A0CF() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesCreateRequest = serde_json::from_str(
        r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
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
async fn PinnedOrdinary4BD821971C0F562A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.remix")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenVideosRemixRequest = serde_json::from_str(r#"{"prompt":"x"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Videos().Remix("video_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/videos/video_123/remix",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Videos().PrepareRemix("video_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenVideo = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/videos/video_123/remix",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenVideo =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/videos/video_123/remix",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"x"}"#)?,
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
async fn PinnedOrdinary4E37CC3A223F80AD() -> TestResult {
    let params: Admin::GenAdminOrganizationDataRetentionUpdateRequest =
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .DataRetention()
        .Update(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .DataRetention()
        .PrepareUpdate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationDataRetention = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationDataRetention =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"zero_data_retention"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4F17279214B811E7() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .Create("project_id", "group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareCreate("project_id", "group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsGroupsRoleCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsGroupsRoleCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5055AA365CDA8A7A() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Update("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareUpdate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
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
async fn PinnedOrdinary5239F0408BE8A853() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersCreateRequest =
        serde_json::from_str(
            r#"{"audience":"x","issuer":"x","name":"x","type":"oidc","attribute_transformations":[{"attribute":"x","expression":"x"}],"description":"description","enabled":true,"verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audience":"x","issuer":"x","name":"x","type":"oidc","attribute_transformations":[{"attribute":"x","expression":"x"}],"description":"description","enabled":true,"verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audience":"x","issuer":"x","name":"x","type":"oidc","attribute_transformations":[{"attribute":"x","expression":"x"}],"description":"description","enabled":true,"verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"audience":"x","issuer":"x","name":"x","type":"oidc","attribute_transformations":[{"attribute":"x","expression":"x"}],"description":"description","enabled":true,"verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5454BF01C9268810() -> TestResult {
    let params: Admin::GenAdminOrganizationUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .Create("user_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .PrepareCreate("user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsersRoleCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsersRoleCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5783FE40F0AB0328() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .List("session_id", "subagent_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .PrepareList("session_id", "subagent_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5AD42B5400FF9351() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageModerationsRequest = serde_json::from_str(
        r#"{"start_time":0,"api_key_ids":["string"],"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"user_ids":["string"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .Moderations(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareModerations(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageModerationsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageModerationsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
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
async fn PinnedOrdinary5C7FCCA78978557A() -> TestResult {
    let params: Extra::GenContainersListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Containers().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Containers().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenContainerListResponse, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenContainerListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5FA7C7B02782FB0F() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Update("vault_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .PrepareUpdate("vault_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsVault = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsVault =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary61C98B2206E310F4() -> TestResult {
    let params: Extra::GenLiveSessionsReferRequest =
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Live()
        .Sessions()
        .Refer("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Live()
        .Sessions()
        .PrepareRefer("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6421C08AA11699F9() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsApiKeysUpdateRequest = serde_json::from_str(
        r#"{"expires_in_seconds":1,"scopes":["api.all.read"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .Update("project_id", "api_key_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"scopes":["api.all.read"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareUpdate("project_id", "api_key_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectAPIKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"scopes":["api.all.read"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectAPIKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"scopes":["api.all.read"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary65FEFCFD01A11B96() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Skills().Retrieve("skill_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Skills().PrepareRetrieve("skill_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenSkill = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenSkill =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6751693368281644() -> TestResult {
    let params: Admin::GenAdminOrganizationTextWatermarkingUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .TextWatermarking()
        .Update(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .TextWatermarking()
        .PrepareUpdate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationTextWatermarking = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationTextWatermarking =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary691878EC9A505226() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Update("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareUpdate("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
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
async fn PinnedOrdinary6A5162FA72C63CF8() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresSessionsListRequest =
        serde_json::from_str(r#"{"limit":1,"page":"page"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Sessions()
        .List("store_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Sessions()
        .PrepareList("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Extra::GenBetaAgentSession, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Extra::GenBetaAgentSession, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary6AD530927847992B() -> TestResult {
    let params: Admin::GenAdminOrganizationRolesCreateRequest =
        serde_json::from_str(r#"{"permissions":["string"],"role_name":"role_name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Roles()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"permissions":["string"],"role_name":"role_name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationRole = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"permissions":["string"],"role_name":"role_name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationRole =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"permissions":["string"],"role_name":"role_name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6DB4E74F87ED5286() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"webhook_endpoint.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .Delete("whe_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"webhook_endpoint.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareDelete("whe_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookDeletion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"webhook_endpoint.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookDeletion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"webhook_endpoint.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7070EBA42B4AB6E6() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsModelPermissionsUpdateRequest =
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["string"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .Update("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["string"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .PrepareUpdate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectModelPermissions = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["string"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectModelPermissions =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["string"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary722288FFAD266019() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvider, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvider, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary747ED94A2331A13D() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageDecisionsRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .Decisions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/decisions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareDecisions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageDecisionsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/decisions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageDecisionsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/decisions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7593805FAA5BDD15() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsCreateRequest =
        serde_json::from_str(r#"{"model":"gpt-4.1"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-4.1"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Assistants().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAssistant = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-4.1"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAssistant =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-4.1"}"#)?,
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
async fn PinnedOrdinary76F155156C5BE2EA() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"role.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Roles()
        .Delete("role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"role.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareDelete("role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationRoleDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"role.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationRoleDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"role.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary78A9D49CE558EFFF() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsCreateRequest =
        serde_json::from_str(r#"{"group_id":"group_id","role":"role"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Create("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"group_id":"group_id","role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .PrepareCreate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectGroup = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"group_id":"group_id","role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectGroup =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"group_id":"group_id","role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7DC8D0E5E52C698E() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsCreateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Create("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareCreate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7F19743BF676F498() -> TestResult {
    let params: Extra::GenLiveSessionsAcceptRequest = serde_json::from_str(
        r#"{"session":{"model":"x","type":"live","audio":{"output":{"voice":"alloy"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}]}}"#,
    )?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Live()
        .Sessions()
        .Accept("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"x","type":"live","audio":{"output":{"voice":"alloy"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}]}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Live()
        .Sessions()
        .PrepareAccept("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"x","type":"live","audio":{"output":{"voice":"alloy"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}]}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"x","type":"live","audio":{"output":{"voice":"alloy"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}]}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary822BA647C659F6D2() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersCreateRequest =
        serde_json::from_str(r#"{"audience":"x","issuer":"x","name":"x","type":"oidc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvider =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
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
async fn PinnedOrdinary85776E1C91CACCC7() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.external_storage.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .Delete("extstorage_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.external_storage.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_storage/extstorage_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareDelete("extstorage_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalStorageDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.external_storage.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_storage/extstorage_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationExternalStorageDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.external_storage.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/external_storage/extstorage_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary88F2DA203FE0EF61() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresNotesDeleteRequest =
        serde_json::from_str(r#"{"expected_revision":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .Delete("store_id", "note_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/memory_stores/store_id/notes/note_id",
        serde_json::from_str(r#"[["expected_revision","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .PrepareDelete("store_id", "note_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsMemoryStoresMemoryNoteDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/memory_stores/store_id/notes/note_id",
        serde_json::from_str(r#"[["expected_revision","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsMemoryStoresMemoryNoteDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/memory_stores/store_id/notes/note_id",
        serde_json::from_str(r#"[["expected_revision","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8A686B8FA6D6829B() -> TestResult {
    let params: Extra::GenLiveSessionsForkRequest = serde_json::from_str(
        r#"{"transport":{"sdp":"x","type":"webrtc"},"session":{"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"responses","acknowledgement_delay_ms":0,"responses":{"instructions":"instructions","max_output_tokens":16,"model":"model","parallel_tool_calls":true,"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"verbosity":"low"},"tool_choice":"auto","tools":[{"name":"name","type":"function","description":"description","parameters":{"foo":"bar"},"strict":true}]}},"store":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Live().Sessions().Fork("session_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/fork",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"transport":{"sdp":"x","type":"webrtc"},"session":{"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"responses","acknowledgement_delay_ms":0,"responses":{"instructions":"instructions","max_output_tokens":16,"model":"model","parallel_tool_calls":true,"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"verbosity":"low"},"tool_choice":"auto","tools":[{"name":"name","type":"function","description":"description","parameters":{"foo":"bar"},"strict":true}]}},"store":true}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Live()
        .Sessions()
        .PrepareFork("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenLiveSessionForkResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/fork",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"transport":{"sdp":"x","type":"webrtc"},"session":{"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"responses","acknowledgement_delay_ms":0,"responses":{"instructions":"instructions","max_output_tokens":16,"model":"model","parallel_tool_calls":true,"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"verbosity":"low"},"tool_choice":"auto","tools":[{"name":"name","type":"function","description":"description","parameters":{"foo":"bar"},"strict":true}]}},"store":true}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenLiveSessionForkResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/fork",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"transport":{"sdp":"x","type":"webrtc"},"session":{"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"responses","acknowledgement_delay_ms":0,"responses":{"instructions":"instructions","max_output_tokens":16,"model":"model","parallel_tool_calls":true,"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"verbosity":"low"},"tool_choice":"auto","tools":[{"name":"name","type":"function","description":"description","parameters":{"foo":"bar"},"strict":true}]}},"store":true}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8BA99CEF84D1620F() -> TestResult {
    let params: Admin::GenAdminOrganizationRolesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client.Admin().Organization().Roles().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client.Admin().Organization().Roles().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8CD36C5230A0CEE3() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"agent.session.artifact.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .Delete("session_id", "artifact_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.session.artifact.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/session_id/artifacts/artifact_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .PrepareDelete("session_id", "artifact_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsSessionsSessionArtifactDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.session.artifact.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/session_id/artifacts/artifact_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsSessionsSessionArtifactDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.session.artifact.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/session_id/artifacts/artifact_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8F0D1023627C4D8B() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .Retrieve("whe_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareRetrieve("whe_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEndpoint = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEndpoint =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary930BD74035437F79() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .Create("automation_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareCreate("automation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsAutomationsAutomationInvocation = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsAutomationsAutomationInvocation =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary961E6336A8E0B2FE() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Resume("automation_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareResume("automation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenAutomationRootUnion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenAutomationRootUnion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary993B3E17BF39503E() -> TestResult {
    let params: Indexed::GenBetaResponsesCreateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234","openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Responses().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Responses().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenBetaBetaResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9A9147249E868759() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageCompletionsRequest = serde_json::from_str(
        r#"{"start_time":0,"api_key_ids":["string"],"api_source":"agents_api","batch":true,"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"user_ids":["string"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .Completions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/completions",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["api_source","agents_api"],["batch","true"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareCompletions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageCompletionsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/completions",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["api_source","agents_api"],["batch","true"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageCompletionsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/completions",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["api_source","agents_api"],["batch","true"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9BCAB1C83BEBF4B5() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesUpdateRequest =
        serde_json::from_str(r#"{"name":"name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Update("certificate_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareUpdate("certificate_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationCertificate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationCertificate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9D966EDC3CFF0DB2() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Retrieve("session_id", "turn_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .PrepareRetrieve("session_id", "turn_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsSessionsTurn = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsSessionsTurn =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9FEBFF30F4A46E66() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsRolesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .List("group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareList("group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroupsRoleListResponse, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroupsRoleListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA0AE1C1BBCF42FBE() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageCostsRequest = serde_json::from_str(
        r#"{"start_time":1796256000,"api_key_ids":["string"],"api_source":"agents_api","bucket_width":"1d","end_time":1796342400,"group_by":["project_id"],"limit":0,"line_items":["string"],"model_families":"x","page":"page","project_ids":["string"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client.Admin().Organization().Usage().Costs(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareCosts(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageCostsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageCostsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryA1D4245CF1E4FD45() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Vaults().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Vaults().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsVault = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsVault =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA2CA20FE3E7EF578() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest =
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x"}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Create("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareCreate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA439350DDB4ACEE3() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsApiKeysUpdateRequest =
        serde_json::from_str(r#"{"scopes":["api.all.read"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .Update("project_id", "api_key_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"scopes":["api.all.read"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareUpdate("project_id", "api_key_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectAPIKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"scopes":["api.all.read"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectAPIKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"scopes":["api.all.read"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA6078A70939CE714() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Pause("automation_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PreparePause("automation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenAutomationRootUnion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenAutomationRootUnion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA9F8ED24B00A4E96() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUpdateRequest = serde_json::from_str(
        r#"{"external_key_id":"external_key_id","geography":"geography","name":"name"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Update("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_key_id":"external_key_id","geography":"geography","name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareUpdate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProject = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_key_id":"external_key_id","geography":"geography","name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProject =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_key_id":"external_key_id","geography":"geography","name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryAC6E3689668A901A() -> TestResult {
    let params: Extra::GenRealtimeCallsAcceptRequest = serde_json::from_str(
        r#"{"type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}"#,
    )?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Realtime().Calls().Accept("call_id", &params).await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-realtime-2.1","type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Realtime()
        .Calls()
        .PrepareAccept("call_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-realtime-2.1","type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-realtime-2.1","type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryAF228FA2F0F93227() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .List("session_id", "subagent_id", "turn_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .PrepareList("session_id", "subagent_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB08A384274BF280A() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsTurnsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsTurn, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsTurn, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB2DF205B3F7F9BAF() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Automations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once","run_at":1}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenAutomationRootUnion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once","run_at":1}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenAutomationRootUnion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once","run_at":1}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB5F501364853F075() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageWebSearchCallsRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .WebSearchCalls(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareWebSearchCalls(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageWebSearchCallsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageWebSearchCallsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/web_search_calls",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB84BBA8238B54FDF() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Retrieve("vault_id", "credential_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareRetrieve("vault_id", "credential_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsVaultsCredential = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsVaultsCredential =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryBBC45DBD9182F386() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic","metadata":{}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Automations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic","metadata":{}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenAutomationRootUnion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic","metadata":{}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenAutomationRootUnion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic","metadata":{}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryBF65C6A0DB35E5C6() -> TestResult {
    let params: Extra::GenLiveSessionsRejectRequest =
        serde_json::from_str(r#"{"status_code":486}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Live()
        .Sessions()
        .Reject("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":486}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Live()
        .Sessions()
        .PrepareReject("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":486}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":486}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC1367376E407BD67() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"vault.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Vaults().Delete("vault_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"vault.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/vault_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Vaults().PrepareDelete("vault_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsVaultDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"vault.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/vault_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsVaultDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"vault.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/vault_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC28054EA94450351() -> TestResult {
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
    let params: Indexed::GenEvalsRunsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().List("eval_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().PrepareList("eval_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Indexed::GenEvalsRunListResponse, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Indexed::GenEvalsRunListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs",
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
async fn PinnedOrdinaryC44C53801BF10D52() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Retrieve("certificate_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareRetrieve("certificate_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationCertificate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationCertificate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC5629CADECB98B09() -> TestResult {
    let params: Indexed::GenBetaResponsesCancelRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Responses()
        .Cancel("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareCancel("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenBetaBetaResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryC5D3D30FB85B262B() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsUsersListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .List("group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .PrepareList("group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroupsOrganizationGroupUser, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroupsOrganizationGroupUser, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"email":"fixture","id":"fixture","name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC6EFB59305D03E5F() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .Retrieve("extstorage_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage/extstorage_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareRetrieve("extstorage_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalStorageConfiguration = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage/extstorage_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationExternalStorageConfiguration =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage/extstorage_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC7E2F6A9D38CDF00() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalStorageListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalStorageConfiguration, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalStorageConfiguration, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryC9A928E5197990C1() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"alert_rule_id":"fixture","created_at":1,"dimensions":{"http_status":1,"model":"fixture","observability_tag":"fixture","project_id":"fixture","service_tier":"fixture"},"group_by":["fixture"],"id":"fixture","measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .Alerts()
        .Retrieve("x", "alert_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"alert_rule_id":"fixture","created_at":1,"dimensions":{"http_status":1,"model":"fixture","observability_tag":"fixture","project_id":"fixture","service_tier":"fixture"},"group_by":["fixture"],"id":"fixture","measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .Alerts()
        .PrepareRetrieve("x", "alert_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"alert_rule_id":"fixture","created_at":1,"dimensions":{"http_status":1,"model":"fixture","observability_tag":"fixture","project_id":"fixture","service_tier":"fixture"},"group_by":["fixture"],"id":"fixture","measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"alert_rule_id":"fixture","created_at":1,"dimensions":{"http_status":1,"model":"fixture","observability_tag":"fixture","project_id":"fixture","service_tier":"fixture"},"group_by":["fixture"],"id":"fixture","measurement":{"fixture":true},"object":"health.alert","occurred_at":1,"type":"triggered","window":{"ended_at":1,"started_at":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCC31CEE356CA2A08() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageWebSearchCallsRequest = serde_json::from_str(
        r#"{"start_time":0,"api_key_ids":["string"],"bucket_width":"1m","context_levels":["low"],"end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"user_ids":["string"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .WebSearchCalls(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareWebSearchCalls(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageWebSearchCallsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageWebSearchCallsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryCDA02D3347136842() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageFileSearchCallsRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .FileSearchCalls(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareFileSearchCalls(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageFileSearchCallsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageFileSearchCallsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCECC22A72B50E32B() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresCreateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsHistoryStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsHistoryStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD1E7B1D53BAEC505() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .Retrieve("project_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareRetrieve("project_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationRole = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationRole =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD39A11086CBF06A2() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersCreateRequest =
        serde_json::from_str(r#"{"role":"role"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Create("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareCreate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD5BFC37E5862CB49() -> TestResult {
    let params: Extra::GenBetaAgentsUpdateRequest = serde_json::from_str(
        r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Update("agent_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","service_tier":"auto","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().PrepareUpdate("agent_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgent = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","service_tier":"auto","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgent =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","service_tier":"auto","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD762CD867F6CD774() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .Retrieve("project_id", "user_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareRetrieve("project_id", "user_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsUsersRoleRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsUsersRoleRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryD994D207DAF6B3D4() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .Delete("group_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareDelete("group_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupsRoleDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationGroupsRoleDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDC6780A99E7D295B() -> TestResult {
    let params: Extra::GenWebhooksListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenWebhooksWebhookEndpoint, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenWebhooksWebhookEndpoint, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDCF740C270566C55() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesCreateRequest =
        serde_json::from_str(r#"{"certificate":"certificate","name":"name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"certificate","name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationCertificate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"certificate","name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationCertificate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"certificate","name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDEAF3258CA0D248F() -> TestResult {
    let params: Extra::GenBetaAgentsCreateRequest = serde_json::from_str(r#"{"model":"model"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"model"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgent = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"model"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgent =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"model"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDFC4240D1210695F() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .Create("group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareCreate("group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupsRoleCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationGroupsRoleCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"group":{"created_at":1,"id":"fixture","name":"fixture","object":"group","scim_managed":true},"object":"group.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE15F8319BEDA27C9() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .Create("project_id", "user_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareCreate("project_id", "user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsUsersRoleCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsUsersRoleCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"user.role","role":{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"},"user":{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/projects/project_id/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE325ECDDF662FE87() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .ListRateLimits("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/rate_limits",
        serde_json::from_str(r#"[["after","after"],["before","before"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .PrepareListRateLimits("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectRateLimit, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/rate_limits",
        serde_json::from_str(r#"[["after","after"],["before","before"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectRateLimit, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/rate_limits",
        serde_json::from_str(r#"[["after","after"],["before","before"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE3D7FA27B7EC06D8() -> TestResult {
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
    let params: Extra::GenBetaThreadsCreateAndRunRequest =
        serde_json::from_str(r#"{"assistant_id":"assistant_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().CreateAndRun(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"assistant_id":"assistant_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().PrepareCreateAndRun(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsRun = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"assistant_id":"assistant_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsRun =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"assistant_id":"assistant_id"}"#)?,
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
async fn PinnedOrdinaryE511EA3964B42BBD() -> TestResult {
    let params: Indexed::GenConversationsItemsCreateRequest = serde_json::from_str(
        r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}],"include":["file_search_call.results"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Conversations()
        .Items()
        .Create("conv_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(
            r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareCreate("conv_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenConversationsConversationItemList = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(
            r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenConversationsConversationItemList =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(
            r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE6924EAC3286186C() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.completions.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenCompletionsCreateRequest =
        serde_json::from_str(r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test."}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"fixture":true},"text":"fixture"}],"created":1,"id":"fixture","model":"fixture","object":"text_completion","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Completions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"fixture":true},"text":"fixture"}],"created":1,"id":"fixture","model":"fixture","object":"text_completion","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let decoded: Indexed::GenCompletion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"fixture":true},"text":"fixture"}],"created":1,"id":"fixture","model":"fixture","object":"text_completion","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenCompletion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"fixture":true},"text":"fixture"}],"created":1,"id":"fixture","model":"fixture","object":"text_completion","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryE7E8BFC786BEA422() -> TestResult {
    let params: Indexed::GenConversationsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Conversations().Update("conv_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Conversations().PrepareUpdate("conv_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenConversationsConversation = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenConversationsConversation =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEAB0BCCF6BFC587E() -> TestResult {
    let params: Extra::GenSkillsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Skills().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Skills().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenSkill, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenSkill, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEB4E1098C95B12B2() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"key_ocid":"key_ocid","name":"name","region":"region","type":"oci","vault_ocid":"vault_ocid"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"oci","key_ocid":"key_ocid","region":"region","vault_ocid":"vault_ocid"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"oci","key_ocid":"key_ocid","region":"region","vault_ocid":"vault_ocid"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationExternalKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"oci","key_ocid":"key_ocid","region":"region","vault_ocid":"vault_ocid"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryED54BCFF1970B602() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.project.api_key.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .Delete("project_id", "api_key_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.api_key.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareDelete("project_id", "api_key_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsAPIKeyDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.api_key.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsAPIKeyDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.api_key.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEF380531A0C7A571() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .List("project_id", "user_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareList("project_id", "user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsUsersRoleListResponse, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsUsersRoleListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEFFCBC31209676F7() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendLimitUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["string"],"subject_prefix":"subject_prefix"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .Update("proj_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["string"],"subject_prefix":"subject_prefix"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .PrepareUpdate("proj_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendLimit = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["string"],"subject_prefix":"subject_prefix"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendLimit =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["string"],"subject_prefix":"subject_prefix"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF34F4AB9665ACD80() -> TestResult {
    let params: Extra::GenRealtimeCallsAcceptRequest =
        serde_json::from_str(r#"{"type":"realtime"}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Realtime().Calls().Accept("call_id", &params).await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"type":"realtime"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Realtime()
        .Calls()
        .PrepareAccept("call_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"type":"realtime"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"type":"realtime"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF77A9ECB40416B00() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().MemoryStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().MemoryStores().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsMemoryStore, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsMemoryStore, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFA70DF58F51E95C3() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRolesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFBBD8E3383B89476() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Update("project_id", "alert_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareUpdate("project_id", "alert_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFE07D3B0A5411E3E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenVideosListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Videos().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Videos().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenVideo, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenVideo, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos",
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
async fn PinnedOrdinaryFF4CFA681A83683B() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Update("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareUpdate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProject = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProject =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
