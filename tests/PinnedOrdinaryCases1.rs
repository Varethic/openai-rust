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
async fn PinnedOrdinary001B87159A8C224E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.output_items.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsRunsOutputItemsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Evals()
        .Runs()
        .OutputItems()
        .List("eval_id", "run_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id/output_items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Evals()
        .Runs()
        .OutputItems()
        .PrepareList("eval_id", "run_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Indexed::GenEvalsRunsOutputItemListResponse, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id/output_items",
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
    let decoded: IndexedPage<Indexed::GenEvalsRunsOutputItemListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id/output_items",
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
async fn PinnedOrdinary0163C588E5479EC9() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .Update("project_id", "service_account_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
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
        .ServiceAccounts()
        .PrepareUpdate("project_id", "service_account_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectServiceAccount = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectServiceAccount =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary02BF77B4672DBA8F() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Skills()
        .Versions()
        .Retrieve("skill_123", "version")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions/version",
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
        .PrepareRetrieve("skill_123", "version")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenSkillsSkillVersion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions/version",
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
    let decoded: Extra::GenSkillsSkillVersion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions/version",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary04277D13EB377965() -> TestResult {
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
        .Retrieve("automation_id", "invocation_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id/invocations/invocation_id",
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
        .PrepareRetrieve("automation_id", "invocation_id")?;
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
        "GET",
        "/v1/agents/automations/automation_id/invocations/invocation_id",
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
        "GET",
        "/v1/agents/automations/automation_id/invocations/invocation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary04EE64BCECC39A02() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsFilesCreateRequest =
        serde_json::from_str(r#"{"file_id":"x","path":"x","type":"file_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Create("environment_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"x","path":"x","type":"file_id"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .PrepareCreate("environment_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentFile = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"x","path":"x","type":"file_id"}"#)?,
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
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentFile =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"x","path":"x","type":"file_id"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary06858150C0224F5B() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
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
        .ExternalKeys()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalKey, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalKey, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary09EBA65DC75D7E03() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.user.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Delete("user_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.user.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/user_id",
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
        .PrepareDelete("user_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUserDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.user.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/user_id",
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
    let decoded: Admin::GenAdminOrganizationUserDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.user.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0ABE9A0F66DE8715() -> TestResult {
    let params: Indexed::GenBetaResponsesCompactRequest = serde_json::from_str(
        r#"{"model":"gpt-6.3-astra","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","service_tier":"auto","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Responses().Compact(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.3-astra","service_tier":"auto","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}]}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaCompactedResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.3-astra","service_tier":"auto","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}]}"#,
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
    let decoded: Indexed::GenBetaBetaCompactedResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.3-astra","service_tier":"auto","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}]}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0C835488EE9F0BB3() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCredentialsUpdateRequest = serde_json::from_str(r#"{}"#)?;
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
        .Update("vault_id", "credential_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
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
        .Credentials()
        .PrepareUpdate("vault_id", "credential_id", &params)?;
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
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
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
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0DF18DEC2BD69D3B() -> TestResult {
    let params: Extra::GenRealtimeClientSecretsCreateRequest = serde_json::from_str(
        r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Realtime().ClientSecrets().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Realtime().ClientSecrets().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenRealtimeClientSecretCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}}"#,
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
    let decoded: Extra::GenRealtimeClientSecretCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":10},"session":{"type":"realtime","audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"type":"server_vad","create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary11FEF0E53168146F() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesListRequest =
        serde_json::from_str(r#"{"enabled":true,"limit":1,"page":"page","type":"error_rate"}"#)?;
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
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","page"],["type","error_rate"]]"#,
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
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","page"],["type","error_rate"]]"#,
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
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","page"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary13D5824CBDC91A3D() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/groups",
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
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsProjectGroup, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/groups",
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
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsProjectGroup, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary160C98EFB063E705() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCredentialsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"metadata":{"foo":"string"},"order":"asc","status":"active"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .List("vault_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareList("vault_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsVaultsCredential, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsVaultsCredential, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary175B946EA7FA757A() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsCreateRequest = serde_json::from_str(
        r#"{"environment":{"type":"openai_hosted","capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]},"vault_ids":["string"],"idempotency_key":"x"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"environment":{"type":"openai_hosted","capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#""x""#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentInfo = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"environment":{"type":"openai_hosted","capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#""x""#)?),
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
    let decoded: Extra::GenBetaAgentsEnvironmentInfo =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"environment":{"type":"openai_hosted","capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"environment_template_id":"environment_template_id","files":[{"file_id":"x","path":"x","type":"file_id"}],"network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#""x""#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary198BF6AEAA304DA1() -> TestResult {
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
        r#"{"tool_outputs":[{"output":"output","tool_call_id":"tool_call_id"}],"stream":false}"#,
    )?;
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
        serde_json::from_str(
            r#"{"stream":false,"tool_outputs":[{"output":"output","tool_call_id":"tool_call_id"}]}"#,
        )?,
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
async fn PinnedOrdinary1BB3435F23E58479() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsCreateRequest =
        serde_json::from_str(r#"{"assistant_id":"assistant_id"}"#)?;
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
        .Create("thread_id", &params)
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
        "/v1/threads/thread_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"assistant_id":"assistant_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareCreate("thread_id", &params)?;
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
        "/v1/threads/thread_id/runs",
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
        "/v1/threads/thread_id/runs",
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
async fn PinnedOrdinary1CFB07D4A3F1120D() -> TestResult {
    let params: Admin::GenAdminOrganizationAdminApiKeysCreateRequest =
        serde_json::from_str(r#"{"name":"New Admin Key","expires_in_seconds":2592000}"#)?;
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
        serde_json::from_str(r#"{"name":"New Admin Key","expires_in_seconds":2592000}"#)?,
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
        serde_json::from_str(r#"{"name":"New Admin Key","expires_in_seconds":2592000}"#)?,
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
        serde_json::from_str(r#"{"name":"New Admin Key","expires_in_seconds":2592000}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1DA83754C9D98C48() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsUpdateRequest = serde_json::from_str(
        r#"{"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().Update("thread_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .PrepareUpdate("thread_id", &params)?;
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
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}}}"#,
        )?,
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
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}}}"#,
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
async fn PinnedOrdinary1EB358F63CA61871() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Retrieve("key_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys/key_id",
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
        .PrepareRetrieve("key_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationAdminAPIKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys/key_id",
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
    let decoded: Admin::GenAdminOrganizationAdminAPIKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys/key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary208D2E873C9F74AE() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.project.user.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Delete("project_id", "user_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.user.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/users/user_id",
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
        .PrepareDelete("project_id", "user_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsUserDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.user.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/users/user_id",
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
    let decoded: Admin::GenAdminOrganizationProjectsUserDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.user.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary21F1D605E01BFE75() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"Research vault"}"#)?;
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
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"Research vault"}"#)?,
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
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"Research vault"}"#)?,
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
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"Research vault"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2355BF262785A2FF() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCreateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"x"}"#)?;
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
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"x"}"#)?,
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
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"x"}"#)?,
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
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"x"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary24E8A6ED6BEF9609() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsUpdateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Update("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .PrepareUpdate("session_id", &params)?;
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
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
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
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"model","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary261E56CF8A7FD7DE() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-4.1","description":"description","instructions":"instructions","metadata":{"foo":"string"},"name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
    )?;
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
        serde_json::from_str(
            r#"{"model":"gpt-4.1","description":"description","instructions":"instructions","metadata":{"foo":"string"},"name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
        )?,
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
        serde_json::from_str(
            r#"{"model":"gpt-4.1","description":"description","instructions":"instructions","metadata":{"foo":"string"},"name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
        )?,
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
        serde_json::from_str(
            r#"{"model":"gpt-4.1","description":"description","instructions":"instructions","metadata":{"foo":"string"},"name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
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
async fn PinnedOrdinary288D9C8728304B77() -> TestResult {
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
        r#"{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .Create("thread_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}"#,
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
    let decoded: Extra::GenBetaThreadsMessage = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}"#,
        )?,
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
    let decoded: Extra::GenBetaThreadsMessage =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}"#,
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
async fn PinnedOrdinary2CA756802E4A736F() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Containers()
        .Files()
        .Delete("container_id", "file_id")
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/container_id/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Containers()
        .Files()
        .PrepareDelete("container_id", "file_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/container_id/files/file_id",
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
        "/v1/containers/container_id/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2DEA537A0C363EF4() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Environments().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Environments().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentInfo, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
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
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentInfo, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2ECE94EFF61B1214() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCredentialsCreateRequest = serde_json::from_str(
        r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth","expires_at":"expires_at","refresh":{"client_id":"client_id","refresh_token":"refresh_token","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"},"resource":"resource","scope":"scope"}},"name":"x","metadata":{"foo":"string"}}"#,
    )?;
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
        .Create("vault_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth","expires_at":"expires_at","refresh":{"client_id":"client_id","refresh_token":"refresh_token","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"},"resource":"resource","scope":"scope"}},"name":"x","metadata":{"foo":"string"}}"#,
        )?,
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
        .PrepareCreate("vault_id", &params)?;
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
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth","expires_at":"expires_at","refresh":{"client_id":"client_id","refresh_token":"refresh_token","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"},"resource":"resource","scope":"scope"}},"name":"x","metadata":{"foo":"string"}}"#,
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
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth","expires_at":"expires_at","refresh":{"client_id":"client_id","refresh_token":"refresh_token","token_endpoint":"token_endpoint","token_endpoint_auth":{"type":"none"},"resource":"resource","scope":"scope"}},"name":"x","metadata":{"foo":"string"}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary319D3BC031DD8E08() -> TestResult {
    let params: Indexed::GenConversationsItemsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Conversations()
        .Items()
        .List("conv_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareList("conv_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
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
    let decoded: IndexedPage<Value, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary34A1089A70AA1530() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsInvocationsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .List("automation_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareList("automation_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsAutomationsAutomationInvocation, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsAutomationsAutomationInvocation, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary36A538BD15190FF5() -> TestResult {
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
        .Validate("extstorage_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_storage/extstorage_123/validate",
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
        .PrepareValidate("extstorage_123")?;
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
        "POST",
        "/v1/organization/external_storage/extstorage_123/validate",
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
        "POST",
        "/v1/organization/external_storage/extstorage_123/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary37B34859799D3AF6() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.retrieve")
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
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().Retrieve("thread_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().PrepareRetrieve("thread_id")?;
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
        "GET",
        "/v1/threads/thread_id",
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
        "GET",
        "/v1/threads/thread_id",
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
async fn PinnedOrdinary3874D624109348E5() -> TestResult {
    let params: Extra::GenBetaChatkitSessionsCreateRequest = serde_json::from_str(
        r#"{"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Chatkit().Sessions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
        )?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Chatkit().Sessions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaChatkitChatSession = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
        )?,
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
    let decoded: Extra::GenBetaChatkitChatSession =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"user":"x","workflow":{"id":"id","state_variables":{"foo":"string"},"tracing":{"enabled":true},"version":"version"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
        )?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3BBCB07F9EF9615A() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().Retrieve("whe_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareRetrieve("whe_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEndpoint = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints/whe_123",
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
    let decoded: Extra::GenWebhooksWebhookEndpoint =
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
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3D02B8FEB2E9A88C() -> TestResult {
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
        .Update("thread_id", "run_id", &params)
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
        "/v1/threads/thread_id/runs/run_id",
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
async fn PinnedOrdinary406FD167051E19B3() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest =
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4371B38663C23AC1() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresNotesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .List("store_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id/notes",
        serde_json::from_str(r#"[["after","after"],["limit","1"]]"#)?,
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
        .PrepareList("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsMemoryStoresMemoryNoteMetadata, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id/notes",
        serde_json::from_str(r#"[["after","after"],["limit","1"]]"#)?,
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
    let decoded: IndexedPage<Extra::GenBetaAgentsMemoryStoresMemoryNoteMetadata, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id/notes",
        serde_json::from_str(r#"[["after","after"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4609DC171EDA69EB() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaSubagent, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaSubagent, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary47F3A6B0E87170C0() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary49C3AAA13854BEC1() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsTurnsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .List("session_id", "turn_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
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
        .Items()
        .PrepareList("session_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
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
    let decoded: IndexedPage<Value, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4AE4BB58F2FC0A3D() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","object":"certificate.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Delete("certificate_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"id":"fixture","object":"certificate.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("certificate_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationCertificateDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"id":"fixture","object":"certificate.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Admin::GenAdminOrganizationCertificateDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"id":"fixture","object":"certificate.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4D89C6A0932EEE48() -> TestResult {
    let params: Extra::GenBetaAgentsCreateRequest = serde_json::from_str(
        r#"{"model":"model","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]}"#,
    )?;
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
        serde_json::from_str(
            r#"{"model":"model","service_tier":"auto","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]}"#,
        )?,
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
        "/v1/agents",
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
async fn PinnedOrdinary4EE05A7722A4BCF6() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsRolesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4F51079188F169B7() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksUpdateRequest = serde_json::from_str(r#"{}"#)?;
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
        .Update("whe_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123",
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
        .PrepareUpdate("whe_123", &params)?;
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
        "POST",
        "/v1/organization/webhook_endpoints/whe_123",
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
        "POST",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary50CFCD47EAE0818C() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest =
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
        .Projects()
        .Health()
        .AlertRules()
        .Delete("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)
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
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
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
        .Projects()
        .Health()
        .AlertRules()
        .PrepareDelete("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)?;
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
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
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
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[["expected_version","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary532D3DBCAB7D1E79() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksRotateSecretRequest =
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?;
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
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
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
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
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
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5676E1F4E0B5733D() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Retrieve("group_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id",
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
        .PrepareRetrieve("group_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroup = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id",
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
    let decoded: Admin::GenAdminOrganizationGroup =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5A7AE37B1B58EAB8() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsEventsCreateRequest = serde_json::from_str(
        r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
    )?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Beta()
        .Agents()
        .Sessions()
        .Events()
        .Create("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Events()
        .PrepareCreate("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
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
        "/v1/agents/sessions/session_id/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5C1613F323EE4F87() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresNotesCreateRequest =
        serde_json::from_str(r#"{"content":"content","path":"path"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .Create("store_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/store_id/notes",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"content","path":"path"}"#)?,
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
        .PrepareCreate("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsMemoryStoresMemoryNote = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/store_id/notes",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"content","path":"path"}"#)?,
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
    let decoded: Extra::GenBetaAgentsMemoryStoresMemoryNote =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/store_id/notes",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"content","path":"path"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5D71F5F8889A0693() -> TestResult {
    let params: Extra::GenRealtimeCallsRejectRequest = serde_json::from_str(r#"{}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Realtime().Calls().Reject("call_id", &params).await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Realtime()
        .Calls()
        .PrepareReject("call_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
        "/v1/realtime/calls/call_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5FBA5DB77DDD5C0F() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsFilesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .List("environment_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id/files",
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
        .Environments()
        .Files()
        .PrepareList("environment_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsEnvironmentsEnvironmentFile, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id/files",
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
    let decoded: IndexedNextPage<Extra::GenBetaAgentsEnvironmentsEnvironmentFile, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary621B7BF8C8556CE6() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"organization.spend_limit.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client.Admin().Organization().SpendLimit().Delete().await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"organization.spend_limit.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client.Admin().Organization().SpendLimit().PrepareDelete()?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendLimitDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"organization.spend_limit.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_limit",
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
    let decoded: Admin::GenAdminOrganizationOrganizationSpendLimitDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"organization.spend_limit.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary64E6570EC6C268AA() -> TestResult {
    let params: Extra::GenRealtimeClientSecretsCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Realtime().ClientSecrets().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Realtime().ClientSecrets().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenRealtimeClientSecretCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenRealtimeClientSecretCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#)?,
    )?;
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
async fn PinnedOrdinary66E6E4A02A55A35B() -> TestResult {
    let params: Admin::GenAdminOrganizationInvitesCreateRequest = serde_json::from_str(
        r#"{"email":"email","role":"reader","projects":[{"id":"id","role":"member"}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Invites()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/invites",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"email":"email","role":"reader","projects":[{"id":"id","role":"member"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Invites()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationInvite = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/invites",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"email":"email","role":"reader","projects":[{"id":"id","role":"member"}]}"#,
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
    let decoded: Admin::GenAdminOrganizationInvite =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/invites",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"email":"email","role":"reader","projects":[{"id":"id","role":"member"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6865B21388824B6B() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageEmbeddingsRequest =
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
        .Embeddings(&params)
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
        "/v1/organization/usage/embeddings",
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
        .PrepareEmbeddings(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageEmbeddingsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/embeddings",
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
    let decoded: Admin::GenAdminOrganizationUsageEmbeddingsResponse =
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
        "/v1/organization/usage/embeddings",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary699279DC3D374B22() -> TestResult {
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
        .MemoryStores()
        .Retrieve("store_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id",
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
        .MemoryStores()
        .PrepareRetrieve("store_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsMemoryStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id",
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
    let decoded: Extra::GenBetaAgentsMemoryStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6A7B4A33233318DC() -> TestResult {
    let response = if false { "" } else { r#"{"status":"fixture"}"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Validate("external_key_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"status":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys/external_key_id/validate",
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
        .ExternalKeys()
        .PrepareValidate("external_key_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalKeyValidateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"status":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys/external_key_id/validate",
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
    let decoded: Admin::GenAdminOrganizationExternalKeyValidateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"status":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys/external_key_id/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6BEFECCF21BA2B71() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .SpendLimit()
        .Retrieve()
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_limit",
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
        .SpendLimit()
        .PrepareRetrieve()?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendLimit = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_limit",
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
    let decoded: Admin::GenAdminOrganizationOrganizationSpendLimit =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6EF1A8D0CC437A6E() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendLimitUpdateRequest =
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .SpendLimit()
        .Update(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .SpendLimit()
        .PrepareUpdate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendLimit = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?,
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
    let decoded: Admin::GenAdminOrganizationOrganizationSpendLimit =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary719E534880199211() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRolesCreateRequest = serde_json::from_str(
        r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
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
        .Create("project_id", &params)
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
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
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
        .PrepareCreate("project_id", &params)?;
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
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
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
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary73265C6D5E584EF1() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.delete")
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
        r#"{"deleted":true,"id":"fixture","object":"thread.message.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .Delete("thread_id", "message_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"thread.message.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("thread_id", "message_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsMessageDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"thread.message.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/thread_id/messages/message_id",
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
    let decoded: Extra::GenBetaThreadsMessageDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"thread.message.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
async fn PinnedOrdinary750B097C7DC044CE() -> TestResult {
    let params: Extra::GenRealtimeTranslationsClientSecretsCreateRequest =
        serde_json::from_str(r#"{"session":{"model":"model"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary7650B19859ACE07D() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","name":"name","type":"gcp","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id"}"#,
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
            r#"{"name":"name","type":"gcp","audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id"}"#,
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
            r#"{"name":"name","type":"gcp","audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id"}"#,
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
            r#"{"name":"name","type":"gcp","audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary77D1A1E403618A5A() -> TestResult {
    let params: Extra::GenWebhooksUpdateRequest = serde_json::from_str(
        r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().Update("whe_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareUpdate("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEndpoint = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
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
    let decoded: Extra::GenWebhooksWebhookEndpoint =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7CFCA8BB1F2436F0() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest =
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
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
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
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
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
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
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7EA3ABBEECF269E0() -> TestResult {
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
        .Cancel("thread_id", "run_id")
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
        "/v1/threads/thread_id/runs/run_id/cancel",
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
async fn PinnedOrdinary81828C615D17312C() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesUpdateRequest =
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
        serde_json::from_str(r#"{}"#)?,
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
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary83DD553883E93F4F() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"detailed_explanation":"fixture","error_type":"potentially_unintended_data_transfer","id":"fixture","model":"fixture","object":"safety.alert","reason":"fixture","request_id":"fixture","request_paused":true,"response_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Safety().Alerts().Retrieve("id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"detailed_explanation":"fixture","error_type":"potentially_unintended_data_transfer","id":"fixture","model":"fixture","object":"safety.alert","reason":"fixture","request_id":"fixture","request_paused":true,"response_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/alerts/id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Safety().Alerts().PrepareRetrieve("id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenSafetySafetyAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"detailed_explanation":"fixture","error_type":"potentially_unintended_data_transfer","id":"fixture","model":"fixture","object":"safety.alert","reason":"fixture","request_id":"fixture","request_paused":true,"response_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/alerts/id",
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
    let decoded: Indexed::GenSafetySafetyAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"detailed_explanation":"fixture","error_type":"potentially_unintended_data_transfer","id":"fixture","model":"fixture","object":"safety.alert","reason":"fixture","request_id":"fixture","request_paused":true,"response_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/alerts/id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary87DBF0335B9A34C4() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_accounts",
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
        .ServiceAccounts()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectServiceAccount, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_accounts",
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectServiceAccount, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_accounts",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8A440408A790C5EC() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsArtifactsListRequest = serde_json::from_str(
        r#"{"after":"after","environment_id":"environment_id","limit":1,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts",
        serde_json::from_str(
            r#"[["after","after"],["environment_id","environment_id"],["limit","1"],["order","asc"]]"#,
        )?,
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
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsSessionArtifact, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts",
        serde_json::from_str(
            r#"[["after","after"],["environment_id","environment_id"],["limit","1"],["order","asc"]]"#,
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
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsSessionArtifact, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts",
        serde_json::from_str(
            r#"[["after","after"],["environment_id","environment_id"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8B6F4AB24C392AC2() -> TestResult {
    let params: Indexed::GenBetaResponsesInputItemsListRequest = serde_json::from_str(
        r#"{"after":"after","include":["file_search_call.results"],"limit":0,"order":"asc","openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Responses()
        .InputItems()
        .List("response_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .InputItems()
        .PrepareList("response_id", &params)?;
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
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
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
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8C378092B7A1F0E4() -> TestResult {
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
        .Retrieve("external_key_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys/external_key_id",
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
        .ExternalKeys()
        .PrepareRetrieve("external_key_id")?;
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
        "GET",
        "/v1/organization/external_keys/external_key_id",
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
        "GET",
        "/v1/organization/external_keys/external_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8DA59E6556E3A137() -> TestResult {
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
        .Retrieve()
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"organization.text_watermarking"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/text_watermarking",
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
        .TextWatermarking()
        .PrepareRetrieve()?;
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
        "GET",
        "/v1/organization/text_watermarking",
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
        "GET",
        "/v1/organization/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9222763687DDB03D() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageEmbeddingsRequest = serde_json::from_str(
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
        .Embeddings(&params)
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
        "/v1/organization/usage/embeddings",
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
        .PrepareEmbeddings(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageEmbeddingsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/embeddings",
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
    let decoded: Admin::GenAdminOrganizationUsageEmbeddingsResponse =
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
        "/v1/organization/usage/embeddings",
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
async fn PinnedOrdinary934638210BADC1C8() -> TestResult {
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
        .Users()
        .Roles()
        .Retrieve("user_id", "role_id")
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
        .PrepareRetrieve("user_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsersRoleRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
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
    let decoded: Admin::GenAdminOrganizationUsersRoleRetrieveResponse =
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
        "/v1/organization/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary97964112AD901EDB() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresUpdateRequest = serde_json::from_str(r#"{}"#)?;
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
        .MemoryStores()
        .Update("store_id", &params)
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
        "/v1/agents/memory_stores/store_id",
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
        .MemoryStores()
        .PrepareUpdate("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsMemoryStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/store_id",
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
    let decoded: Extra::GenBetaAgentsMemoryStore =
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
        "/v1/agents/memory_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary99E3CABD543E62C4() -> TestResult {
    let params: Indexed::GenConversationsItemsCreateRequest =
        serde_json::from_str(r#"{"items":[{"content":"string","role":"user","type":"message"}]}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"items":[{"content":"string","role":"user","type":"message"}]}"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"items":[{"content":"string","role":"user","type":"message"}]}"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"items":[{"content":"string","role":"user","type":"message"}]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9B8BF71E3A31CADD() -> TestResult {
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
        .Retrieve("x")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareRetrieve("x")?;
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
        "GET",
        "/v1/organization/workload_identity_providers/x",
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
async fn PinnedOrdinary9D269D445DF95C9B() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsTracesListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9E063592D28502FE() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest =
        serde_json::from_str(r#"{"default":"standard"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .Update("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default":"standard"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .PrepareUpdate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectServiceTierSettings = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default":"standard"}"#)?,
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectServiceTierSettings =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default":"standard"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA012C63B6FB77B0C() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .Retrieve("store_id", "note_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id/notes/note_id",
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
        .MemoryStores()
        .Notes()
        .PrepareRetrieve("store_id", "note_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsMemoryStoresMemoryNote = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id/notes/note_id",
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
    let decoded: Extra::GenBetaAgentsMemoryStoresMemoryNote =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"content":"fixture","created_at":1,"id":"fixture","path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/store_id/notes/note_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA16B9851F45CB198() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsCreateRequest = serde_json::from_str(
        r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom"},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom"},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom"},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}]}"#,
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
    let decoded: Indexed::GenEvalCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom"},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}]}"#,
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
async fn PinnedOrdinaryA1EEDE4E2D58CF08() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Live().Sessions().Hangup("session_id").await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Live().Sessions().PrepareHangup("session_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/hangup",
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
        "/v1/live/sessions/session_id/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA363CA7C6A290179() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.list")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let decoded: IndexedPage<Extra::GenBetaAssistant, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAssistant, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryA5B3853B2EBF3461() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"project.spend_limit.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .Delete("proj_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.spend_limit.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/proj_123/spend_limit",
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
        .SpendLimit()
        .PrepareDelete("proj_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendLimitDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.spend_limit.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/proj_123/spend_limit",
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendLimitDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.spend_limit.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/proj_123/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA8A91A599B11ECCC() -> TestResult {
    let params: Extra::GenWebhooksListRequest =
        serde_json::from_str(r#"{"after":"whe_123","limit":1}"#)?;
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
        serde_json::from_str(r#"[["after","whe_123"],["limit","1"]]"#)?,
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
        serde_json::from_str(r#"[["after","whe_123"],["limit","1"]]"#)?,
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
        serde_json::from_str(r#"[["after","whe_123"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryAAF87A659304F1F7() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc","purpose":"ekm"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["purpose","ekm"]]"#,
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
        .ExternalKeys()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalKey, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["purpose","ekm"]]"#,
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalKey, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_keys",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["purpose","ekm"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryAD61E630E82B8A83() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"group.user.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .Delete("group_id", "user_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"group.user.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/group_id/users/user_id",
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
        .PrepareDelete("group_id", "user_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupsUserDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"group.user.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/group_id/users/user_id",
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
    let decoded: Admin::GenAdminOrganizationGroupsUserDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"group.user.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/group_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB013C8FDEB7F71BD() -> TestResult {
    let params: Indexed::GenConversationsItemsRetrieveRequest =
        serde_json::from_str(r#"{"include":["file_search_call.results"]}"#)?;
    let response = if false { "" } else { r#"{"fixture":true}"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Conversations()
        .Items()
        .Retrieve("conv_123", "msg_abc", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"fixture":true}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareRetrieve("conv_123", "msg_abc", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Value = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"fixture":true}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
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
    let decoded: Value = serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"fixture":true}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB2414C722E389D03() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.invite.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Invites()
        .Delete("invite_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.invite.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/invites/invite_id",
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
        .Invites()
        .PrepareDelete("invite_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationInviteDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.invite.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/invites/invite_id",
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
    let decoded: Admin::GenAdminOrganizationInviteDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.invite.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/invites/invite_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB5A47E6B73B87CD1() -> TestResult {
    let params: Extra::GenContainersCreateRequest = serde_json::from_str(r#"{"name":"name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Containers().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Containers().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenContainerCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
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
    let decoded: Extra::GenContainerCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB72A7029BA6A4D42() -> TestResult {
    let params: Admin::GenAdminOrganizationUsersRolesListRequest = serde_json::from_str(r#"{}"#)?;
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
        .Users()
        .Roles()
        .List("user_id", &params)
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
        "/v1/organization/users/user_id/roles",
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
        .PrepareList("user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationUsersRoleListResponse, false> =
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
        "/v1/organization/users/user_id/roles",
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
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationUsersRoleListResponse, false> =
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
        "/v1/organization/users/user_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB9A82E0AAEC469A6() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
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
        .Update("x", "x", &params)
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
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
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
        .FederationRules()
        .PrepareUpdate("x", "x", &params)?;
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
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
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
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryBC593949084A020C() -> TestResult {
    let params: Indexed::GenBetaResponsesInputItemsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Responses()
        .InputItems()
        .List("response_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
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
        .InputItems()
        .PrepareList("response_id", &params)?;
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
        "/v1/responses/response_id/input_items",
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
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC006094ED8F42FDF() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Vaults().Retrieve("vault_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id",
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
        .PrepareRetrieve("vault_id")?;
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
        "GET",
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
        "GET",
        "/v1/vaults/vault_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC17B5EE4018423FD() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsListRequest = serde_json::from_str(
        r#"{"after":"after","agent_id":"agent_id","fleet_id":"fleet_id","limit":1,"metadata":{"foo":"string"},"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Sessions().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions",
        serde_json::from_str(
            r#"[["after","after"],["agent_id","agent_id"],["fleet_id","fleet_id"],["limit","1"],["metadata[foo]","string"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Sessions().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentSession, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions",
        serde_json::from_str(
            r#"[["after","after"],["agent_id","agent_id"],["fleet_id","fleet_id"],["limit","1"],["metadata[foo]","string"],["order","asc"]]"#,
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
    let decoded: IndexedPage<Extra::GenBetaAgentSession, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions",
        serde_json::from_str(
            r#"[["after","after"],["agent_id","agent_id"],["fleet_id","fleet_id"],["limit","1"],["metadata[foo]","string"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC2DC818553DAB581() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Chatkit()
        .Threads()
        .Retrieve("cthr_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Chatkit()
        .Threads()
        .PrepareRetrieve("cthr_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaChatkitChatKitThread = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaChatkitChatKitThread =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryC4D62911DE577A24() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.runs.output_items.retrieve")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Evals()
        .Runs()
        .OutputItems()
        .Retrieve("eval_id", "run_id", "output_item_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id/output_items/output_item_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().OutputItems().PrepareRetrieve(
        "eval_id",
        "run_id",
        "output_item_id",
    )?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalsRunsOutputItemRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id/output_items/output_item_id",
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
    let decoded: Indexed::GenEvalsRunsOutputItemRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"sample":{"fixture":{"fixture":true}},"score":0.5,"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id/output_items/output_item_id",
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
async fn PinnedOrdinaryC59AA852ACC2F5F4() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsUsersCreateRequest =
        serde_json::from_str(r#"{"user_id":"user_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"group_id":"fixture","object":"group.user","user_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .Create("group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"group_id":"fixture","object":"group.user","user_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"user_id":"user_id"}"#)?,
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
        .PrepareCreate("group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupsUserCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"group_id":"fixture","object":"group.user","user_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"user_id":"user_id"}"#)?,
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
    let decoded: Admin::GenAdminOrganizationGroupsUserCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"group_id":"fixture","object":"group.user","user_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups/group_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"user_id":"user_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC6060D9FEFE7F31A() -> TestResult {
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
        .Update("thread_id", "run_id", &params)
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
        "/v1/threads/thread_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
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
async fn PinnedOrdinaryC76F1003A247F7C9() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsListRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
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
        .Projects()
        .SpendAlerts()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectSpendAlert, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectSpendAlert, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC95A06EBDE5F313D() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .UpdateRateLimit("project_id", "rate_limit_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/rate_limits/rate_limit_id",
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
        .RateLimits()
        .PrepareUpdateRateLimit("project_id", "rate_limit_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectRateLimit = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/rate_limits/rate_limit_id",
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectRateLimit =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/rate_limits/rate_limit_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCAE3B8A631729D5F() -> TestResult {
    let params: Indexed::GenConversationsCreateRequest = serde_json::from_str(
        r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}],"metadata":{"foo":"string"},"safety_identifier":"safety_identifier"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Conversations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}],"metadata":{"foo":"string"},"safety_identifier":"safety_identifier"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Conversations().PrepareCreate(&params)?;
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
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}],"metadata":{"foo":"string"},"safety_identifier":"safety_identifier"}"#,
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
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"items":[{"content":"string","role":"user","phase":"commentary","type":"message"}],"metadata":{"foo":"string"},"safety_identifier":"safety_identifier"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCCBEEEAC38F041A9() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.delete")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"eval_id":"fixture","object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Delete("eval_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"eval_id":"fixture","object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareDelete("eval_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"eval_id":"fixture","object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/eval_id",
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
    let decoded: Indexed::GenEvalDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"eval_id":"fixture","object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/eval_id",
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
async fn PinnedOrdinaryCE63C447A7CDC181() -> TestResult {
    let params: Indexed::GenBetaResponsesRetrieveRequest = serde_json::from_str(
        r#"{"include":["file_search_call.results"],"include_obfuscation":true,"starting_after":0,"stream":false,"openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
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
        .Retrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareRetrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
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
async fn PinnedOrdinaryCF511D03CF2B4D68() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Retrieve("environment_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id",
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
        .Environments()
        .PrepareRetrieve("environment_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentInfo = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id",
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
    let decoded: Extra::GenBetaAgentsEnvironmentInfo =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD2146B9A32821371() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"order":"asc","type":"openai_hosted"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Environments().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Environments().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentInfo, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentInfo, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"files":[{"fixture":true}],"id":"fixture","object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryD4B83D55A2B30C14() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendAlertsUpdateRequest = serde_json::from_str(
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
        .Update("alert_id", &params)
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
        "/v1/organization/spend_alerts/alert_id",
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
        .PrepareUpdate("alert_id", &params)?;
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
        "/v1/organization/spend_alerts/alert_id",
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
        "/v1/organization/spend_alerts/alert_id",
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
async fn PinnedOrdinaryD6CDFB9CE5E007C9() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.delete")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"video.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Videos().Delete("video_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"video.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/videos/video_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Videos().PrepareDelete("video_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenVideoDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"video.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/videos/video_123",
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
    let decoded: Extra::GenVideoDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"video.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/videos/video_123",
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
async fn PinnedOrdinaryD7A7958F98C7CA55() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","name":"name","type":"gcp","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id","kms_key_version":"kms_key_version","purpose":"ekm"}"#,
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
            r#"{"name":"name","type":"gcp","purpose":"ekm","audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id","kms_key_version":"kms_key_version"}"#,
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
            r#"{"name":"name","type":"gcp","purpose":"ekm","audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id","kms_key_version":"kms_key_version"}"#,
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
            r#"{"name":"name","type":"gcp","purpose":"ekm","audience":"audience","kms_key_location":"kms_key_location","kms_key_name":"kms_key_name","kms_key_ring_name":"kms_key_ring_name","kms_project_id":"kms_project_id","workload_identity_pool_id":"workload_identity_pool_id","workload_identity_project_number":"workload_identity_project_number","workload_identity_provider_id":"workload_identity_provider_id","kms_key_version":"kms_key_version"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDA06A8166673898D() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresListRequest =
        serde_json::from_str(r#"{"limit":1,"page":"page"}"#)?;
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
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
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
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDCBFA1EB4532D205() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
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
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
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
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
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
            r#"{"expression":"x","name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDE029DADF3231691() -> TestResult {
    let params: Admin::GenAdminOrganizationUsersListRequest =
        serde_json::from_str(r#"{"after":"after","emails":["string"],"limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client.Admin().Organization().Users().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client.Admin().Organization().Users().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationUser, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationUser, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryDF6AF65B685C73BA() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.delete")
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
        r#"{"deleted":true,"id":"fixture","object":"thread.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().Delete("thread_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"thread.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().PrepareDelete("thread_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"thread.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/thread_id",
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
    let decoded: Extra::GenBetaThreadDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"thread.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/thread_id",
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
async fn PinnedOrdinaryE03683097D9DE09C() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersListRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE2CE2D7DBFB75133() -> TestResult {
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
        .Retrieve("project_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id",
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
        .PrepareRetrieve("project_id")?;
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
        "GET",
        "/v1/organization/projects/project_id",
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
        "GET",
        "/v1/organization/projects/project_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE38C53425FB1C55B() -> TestResult {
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
        .Retrieve("role_id")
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
        .PrepareRetrieve("role_id")?;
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
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE4741C11E6A3DB59() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        .Groups()
        .Roles()
        .List("project_id", "group_id", &params)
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
        "/v1/projects/project_id/groups/group_id/roles",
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
        .Groups()
        .Roles()
        .PrepareList("project_id", "group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsGroupsRoleListResponse, false> =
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
        "/v1/projects/project_id/groups/group_id/roles",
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
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationProjectsGroupsRoleListResponse, false> =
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
        "/v1/projects/project_id/groups/group_id/roles",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE635F69AAD12F628() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageDecisionsRequest = serde_json::from_str(
        r#"{"start_time":0,"api_key_ids":["string"],"batch":true,"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"user_ids":["string"]}"#,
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
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["batch","true"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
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
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["batch","true"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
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
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["batch","true"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE787B5DE1459892C() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaSubagent, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaSubagent, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"closed_at":1,"id":"fixture","instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryE86AE4E25879B595() -> TestResult {
    let params: Indexed::GenBetaResponsesCompactRequest =
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Responses().Compact(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaCompactedResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenBetaBetaCompactedResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryEB1B666C8C1ED5C0() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .Retrieve("project_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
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
        .HostedToolPermissions()
        .PrepareRetrieve("project_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectHostedToolPermissions = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectHostedToolPermissions =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEBECEF454FD4EF5B() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesCreateRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"{}"#)?,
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
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEE727E5AED987D96() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsListRequest =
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
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEFAC37C6FA5C2913() -> TestResult {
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
        .Archive("project_id")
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
        "/v1/organization/projects/project_id/archive",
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
        .PrepareArchive("project_id")?;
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
        "/v1/organization/projects/project_id/archive",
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
        "/v1/organization/projects/project_id/archive",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF1B46418B1447D6D() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsCreateRequest =
        serde_json::from_str(r#"{"name":"name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"api_key":{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"member"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .Create("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_key":{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"member"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts",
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
        .Projects()
        .ServiceAccounts()
        .PrepareCreate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_key":{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"member"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts",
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
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_key":{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"member"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF4B76BB30B412FE3() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageCompletionsRequest =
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
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF95EB480B2C2E8BB() -> TestResult {
    let params: Admin::GenAdminOrganizationHealthAlertRulesUpdateRequest = serde_json::from_str(
        r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
        .Update("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)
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
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
        .PrepareUpdate("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params)?;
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
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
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
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expected_version":1,"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"name":"x","notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFB33D9FC8DBEED2C() -> TestResult {
    let params: Admin::GenAdminOrganizationInvitesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Invites()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites",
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
        .Invites()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationInvite, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites",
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationInvite, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/invites",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFCF53626601B27F1() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Chatkit()
        .Sessions()
        .Cancel("cksess_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions/cksess_123/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Chatkit()
        .Sessions()
        .PrepareCancel("cksess_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaChatkitChatSession = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions/cksess_123/cancel",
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
    let decoded: Extra::GenBetaChatkitChatSession =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"id":"fixture","max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions/cksess_123/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFEDC415258B349C4() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsFilesListRequest =
        serde_json::from_str(r#"{"limit":1,"order":"asc","page":"page","path":"path"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .List("environment_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[["limit","1"],["order","asc"],["page","page"],["path","path"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .PrepareList("environment_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsEnvironmentsEnvironmentFile, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[["limit","1"],["order","asc"],["page","page"],["path","path"]]"#)?,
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
    let decoded: IndexedNextPage<Extra::GenBetaAgentsEnvironmentsEnvironmentFile, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[["limit","1"],["order","asc"],["page","page"],["path","path"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[test]
fn PinnedOrdinaryExactJsonNumberComparison() {
    use serde_json::json;
    assert!(PinnedWireEqual(
        &json!({"x":[1,-2,0]}),
        &json!({"x":[1.0,-2.0,0.0]})
    ));
    assert!(!PinnedWireEqual(
        &json!(9007199254740993u64),
        &json!(9007199254740992.0)
    ));
    assert!(!PinnedWireEqual(&json!(true), &json!(1)));
    assert!(!PinnedWireEqual(&json!({"x":null}), &json!({})));
}
