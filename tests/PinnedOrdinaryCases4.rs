#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::AdminResources as Admin;
use openai::ExtraResources as Extra;
use openai::IndexedResources as Indexed;
use openai::{IndexedList, IndexedNextPage, IndexedPage};
use serde_json::Value;
#[tokio::test]
async fn PinnedOrdinary00FAA8E5E66FF9AA() -> TestResult {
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
    let params: Indexed::GenEvalsRunsOutputItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc","status":"fail"}"#)?;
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
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["status","fail"]]"#,
        )?,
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
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["status","fail"]]"#,
        )?,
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
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["status","fail"]]"#,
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
async fn PinnedOrdinary026483478A2BDF54() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRolesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary03A690D3123E0AED() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest =
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?;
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
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?,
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
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?,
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
        serde_json::from_str(r#"{"default":"standard","enabled_tiers":"all"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary04921E53BB45F860() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsTurnsItemsListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary05FD936B8B4AA570() -> TestResult {
    let params: Extra::GenBetaChatkitThreadsListItemsRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Chatkit()
        .Threads()
        .ListItems("cthr_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123/items",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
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
        .PrepareListItems("cthr_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenDataRootUnion, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123/items",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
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
    let decoded: IndexedPage<Extra::GenDataRootUnion, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123/items",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary099418B682EC32BB() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .Retrieve("session_id", "outcome_id", "evaluation_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations/evaluation_id",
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
        .PrepareRetrieve("session_id", "outcome_id", "evaluation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsSessionsOutcomeEvaluation = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations/evaluation_id",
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
    let decoded: Extra::GenBetaAgentsSessionsOutcomeEvaluation =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations/evaluation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0AB09B6BBEA5F45A() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsTurnsListRequest = serde_json::from_str(r#"{}"#)?;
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
        "/v1/agents/sessions/session_id/turns",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0B254F67302E71F4() -> TestResult {
    let params: Indexed::GenDecisionsCreateRequest = serde_json::from_str(
        r#"{"input":"string","model":"model","questions":[{"instructions":"string","type":"predicate","name":"name"}],"prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"safety_identifier"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Decisions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","input":"string","questions":[{"instructions":"string","type":"predicate","name":"name"}],"prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"safety_identifier"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Decisions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenDecision = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","input":"string","questions":[{"instructions":"string","type":"predicate","name":"name"}],"prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"safety_identifier"}"#,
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
    let decoded: Indexed::GenDecision =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","input":"string","questions":[{"instructions":"string","type":"predicate","name":"name"}],"prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"safety_identifier"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0D53A489C8B45599() -> TestResult {
    let params: Extra::GenContainersCreateRequest = serde_json::from_str(
        r#"{"name":"name","expires_after":{"anchor":"last_active_at","minutes":0},"file_ids":["string"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
    )?;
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
        serde_json::from_str(
            r#"{"name":"name","expires_after":{"anchor":"last_active_at","minutes":0},"file_ids":["string"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
        )?,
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
        serde_json::from_str(
            r#"{"name":"name","expires_after":{"anchor":"last_active_at","minutes":0},"file_ids":["string"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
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
        serde_json::from_str(
            r#"{"name":"name","expires_after":{"anchor":"last_active_at","minutes":0},"file_ids":["string"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary11F12940A3831523() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsApiKeysListRequest = serde_json::from_str(
        r#"{"after":"after","limit":0,"owner_project_access":"active","status":"active"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["owner_project_access","active"],["status","active"]]"#,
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
        .ApiKeys()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectAPIKey, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["owner_project_access","active"],["status","active"]]"#,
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectAPIKey, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["owner_project_access","active"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary139CFEDD758F3BBF() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesActivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Activate(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareActivate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<Admin::GenAdminOrganizationCertificateActivateResponse> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedList<Admin::GenAdminOrganizationCertificateActivateResponse> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary15C495D02B0895A5() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Containers().Retrieve("container_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Containers().PrepareRetrieve("container_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenContainerRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id",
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
    let decoded: Extra::GenContainerRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary17245868BEE4EE96() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendAlertsCreateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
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
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary19661B46DF231D71() -> TestResult {
    let params: Admin::GenAdminOrganizationHealthAlertRulesListRequest =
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
        .Health()
        .AlertRules()
        .List(&params)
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
        "/v1/organization/health/alert_rules",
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
        .Health()
        .AlertRules()
        .PrepareList(&params)?;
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
        "/v1/organization/health/alert_rules",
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
        "/v1/organization/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1AF3B0E05EB8178B() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageImagesRequest = serde_json::from_str(
        r#"{"start_time":0,"api_key_ids":["string"],"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"sizes":["256x256"],"sources":["image.generation"],"user_ids":["string"]}"#,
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
        .Images(&params)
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
        "/v1/organization/usage/images",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["sizes","256x256"],["sources","image.generation"],["user_ids","string"]]"#,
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
        .PrepareImages(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageImagesResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/images",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["sizes","256x256"],["sources","image.generation"],["user_ids","string"]]"#,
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
    let decoded: Admin::GenAdminOrganizationUsageImagesResponse =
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
        "/v1/organization/usage/images",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["models","string"],["page","page"],["project_ids","string"],["sizes","256x256"],["sources","image.generation"],["user_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1CC5B1CF5DEC9846() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsCreateRequest =
        serde_json::from_str(
            r#"{"name":"name","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?;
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
        serde_json::from_str(
            r#"{"name":"name","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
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
        serde_json::from_str(
            r#"{"name":"name","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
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
        serde_json::from_str(
            r#"{"name":"name","create_service_account_only":true,"expires_in_seconds":1,"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1D8FBC9525D12E76() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendAlertsListRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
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
        .SpendAlerts()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationSpendAlert, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationSpendAlert, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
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
async fn PinnedOrdinary1E993B27A68D2718() -> TestResult {
    let params: Admin::GenAdminOrganizationHealthAlertRulesUpdateRequest =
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
        serde_json::from_str(r#"{"expected_version":1}"#)?,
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
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"expected_version":1}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2016779A4323D4A8() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsUpdateRequest =
        serde_json::from_str(r#"{"name":"name","role":"member"}"#)?;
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
        serde_json::from_str(r#"{"name":"name","role":"member"}"#)?,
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
        serde_json::from_str(r#"{"name":"name","role":"member"}"#)?,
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
        serde_json::from_str(r#"{"name":"name","role":"member"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary21B9773759B6DCBF() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsCreateRequest =
        serde_json::from_str(r#"{"name":"name"}"#)?;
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
        .Create(&params)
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
        "/v1/organization/projects",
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
        .PrepareCreate(&params)?;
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
        "/v1/organization/projects",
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
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary231FB57080003474() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsRetrieveRequest =
        serde_json::from_str(r#"{"group_type":"group"}"#)?;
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
        .Retrieve("project_id", "group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/groups/group_id",
        serde_json::from_str(r#"[["group_type","group"]]"#)?,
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
        .PrepareRetrieve("project_id", "group_id", &params)?;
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
        "GET",
        "/v1/organization/projects/project_id/groups/group_id",
        serde_json::from_str(r#"[["group_type","group"]]"#)?,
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
        "GET",
        "/v1/organization/projects/project_id/groups/group_id",
        serde_json::from_str(r#"[["group_type","group"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2483CD4316B64FC1() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary260922C1B6140189() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client.Admin().Organization().Groups().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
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
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroup, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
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
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroup, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2878C5BC49464CCF() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsCreateRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"{}"#)?,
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
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2C74E600086C9817() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsApiKeysRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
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
        .Retrieve("project_id", "api_key_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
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
        .PrepareRetrieve("project_id", "api_key_id", &params)?;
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
        "GET",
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
        "GET",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2DCE678B0D203C04() -> TestResult {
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
        .Retrieve("project_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"mode":"allow_list","model_ids":["fixture"],"object":"project.model_permissions"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/model_permissions",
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
        .ModelPermissions()
        .PrepareRetrieve("project_id")?;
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
        "GET",
        "/v1/organization/projects/project_id/model_permissions",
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
        "GET",
        "/v1/organization/projects/project_id/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2E501B111D36E03D() -> TestResult {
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
        .Retrieve()
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"object":"organization.data_retention","type":"zero_data_retention"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/data_retention",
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
        .DataRetention()
        .PrepareRetrieve()?;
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
        "GET",
        "/v1/organization/data_retention",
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
        "GET",
        "/v1/organization/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary310208CC26020D5A() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest =
        serde_json::from_str(r#"{"after":"x","limit":1,"order":"asc","service_account_id":"x"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .List("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareList("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
        false,
    > = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
        false,
    > = serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary3365DE12660EC5F3() -> TestResult {
    let params: Extra::GenBetaChatkitThreadsListItemsRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Chatkit()
        .Threads()
        .ListItems("cthr_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123/items",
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
        .PrepareListItems("cthr_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenDataRootUnion, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123/items",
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
    let decoded: IndexedPage<Extra::GenDataRootUnion, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"id":"fixture","inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/cthr_123/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3694FCB8F35924C1() -> TestResult {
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
    let params: Extra::GenBetaThreadsRunsStepsRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Steps()
        .Retrieve("thread_id", "run_id", "step_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
        serde_json::from_str(r#"[]"#)?,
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
    let decoded: Extra::GenBetaThreadsRunsRunStep = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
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
    let decoded: Extra::GenBetaThreadsRunsRunStep =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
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
async fn PinnedOrdinary3777B517FA31D04F() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.admin_api_key.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Delete("key_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.admin_api_key.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("key_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationAdminAPIKeyDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.admin_api_key.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Admin::GenAdminOrganizationAdminAPIKeyDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.admin_api_key.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/admin_api_keys/key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3857897E0420C535() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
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
        .Environments()
        .Templates()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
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
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3A92495E20E235C7() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"chatkit.thread.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Chatkit().Threads().Delete("cthr_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"chatkit.thread.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("cthr_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaChatkitThreadDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"chatkit.thread.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Extra::GenBetaChatkitThreadDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"chatkit.thread.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chatkit/threads/cthr_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3CE5B79A97927800() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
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
        .Templates()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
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
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3F5572E28B4A7CED() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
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
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationWebhookEndpoint, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationWebhookEndpoint, false> =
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
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary41ECDCA07F0E1C75() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRolesCreateRequest =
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
        serde_json::from_str(r#"{"permissions":["string"],"role_name":"role_name"}"#)?,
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
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"permissions":["string"],"role_name":"role_name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary45ABA41CBADB7165() -> TestResult {
    let params: Extra::GenLiveCreateRequest = serde_json::from_str(
        r#"{"session":{"model":"x","audio":{"output":{"voice":"alloy"}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"idle_timeout_s":5,"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}],"wake_policy":{"type":"speech","vad_threshold":0}},"transport":{"sdp":"x","type":"webrtc"}}"#,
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
            r#"{"session":{"model":"x","audio":{"output":{"voice":"alloy"}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"idle_timeout_s":5,"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}],"wake_policy":{"type":"speech","vad_threshold":0}},"transport":{"sdp":"x","type":"webrtc"}}"#,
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
            r#"{"session":{"model":"x","audio":{"output":{"voice":"alloy"}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"idle_timeout_s":5,"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}],"wake_policy":{"type":"speech","vad_threshold":0}},"transport":{"sdp":"x","type":"webrtc"}}"#,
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
            r#"{"session":{"model":"x","audio":{"output":{"voice":"alloy"}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"type":"client","acknowledgement_delay_ms":0},"idle_timeout_s":5,"input":[{"content":[{"text":"text","type":"input_text"}],"role":"developer","id":"id","status":"incomplete","type":"message"}],"instructions":"instructions","safety_identifier":"safety_identifier","speech_eagerness":"low","store":true,"triggers":[{"decisions":{"questions":[{"choices":[{"value":false,"description":"description"},{"value":true,"description":"description"}],"instructions":"string","type":"choice","name":"name"}]},"event_type":"session.input_transcript.delta","type":"decisions"}],"wake_policy":{"type":"speech","vad_threshold":0}},"transport":{"sdp":"x","type":"webrtc"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary47144A6958B2D568() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageVectorStoresRequest =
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
        .VectorStores(&params)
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
        "/v1/organization/usage/vector_stores",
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
        .PrepareVectorStores(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageVectorStoresResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/vector_stores",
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
    let decoded: Admin::GenAdminOrganizationUsageVectorStoresResponse =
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
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary48FD3FFEF5529C85() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageVectorStoresRequest = serde_json::from_str(
        r#"{"start_time":0,"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"page":"page","project_ids":["string"]}"#,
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
        .VectorStores(&params)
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
        "/v1/organization/usage/vector_stores",
        serde_json::from_str(
            r#"[["start_time","0"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"]]"#,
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
        .PrepareVectorStores(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageVectorStoresResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageVectorStoresResponse =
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
async fn PinnedOrdinary4A5AD8FB437F64F1() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"vault.credential.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Delete("vault_id", "credential_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"vault.credential.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("vault_id", "credential_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsVaultsCredentialDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"vault.credential.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Extra::GenBetaAgentsVaultsCredentialDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"vault.credential.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4C01C700CD361695() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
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
        .Retrieve("project_id", "group_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_id":"fixture","group_name":"fixture","group_type":"group","object":"project.group","project_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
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
        .PrepareRetrieve("project_id", "group_id", &params)?;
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
        "GET",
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
        "GET",
        "/v1/organization/projects/project_id/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4ED08C1CD87E041A() -> TestResult {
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
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let decoded: IndexedPage<Indexed::GenEvalListResponse, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Indexed::GenEvalListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary4F4D5B6C76B83BEC() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresNotesListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary50A708CB6BAF33F6() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"agent.automation.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Delete("automation_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.automation.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("automation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsAutomationDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.automation.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Extra::GenBetaAgentsAutomationDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.automation.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary52E2995DC7C335C4() -> TestResult {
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
    let params: Extra::GenVideosListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
async fn PinnedOrdinary54D5D5D904F72BA3() -> TestResult {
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
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Cancel("eval_id", "run_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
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
    let decoded: Indexed::GenEvalsRunCancelResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalsRunCancelResponse =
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
async fn PinnedOrdinary589BFE10C74219F6() -> TestResult {
    let params: Indexed::GenConversationsCreateRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"{}"#)?,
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
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5AF23A1DD38DE3FF() -> TestResult {
    let params: Indexed::GenBetaResponsesInputTokensCountRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"input_tokens":1,"object":"response.input_tokens"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Responses()
        .InputTokens()
        .Count(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .InputTokens()
        .PrepareCount(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaResponsesInputTokenCountResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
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
    let decoded: Indexed::GenBetaResponsesInputTokenCountResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5D68F113F1FEAC0D() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageImagesRequest =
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
        .Images(&params)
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
        "/v1/organization/usage/images",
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
        .PrepareImages(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageImagesResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageImagesResponse =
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
        "/v1/organization/usage/images",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5FB30430ACE55F21() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersRolesListRequest =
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary620C9AC19DCA3515() -> TestResult {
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
    let params: Extra::GenBetaThreadsMessagesListRequest = serde_json::from_str(
        r#"{"after":"after","before":"before","limit":0,"order":"asc","run_id":"run_id"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .List("thread_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"],["run_id","run_id"]]"#,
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
        .Messages()
        .PrepareList("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaThreadsMessage, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"],["run_id","run_id"]]"#,
        )?,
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
    let decoded: IndexedPage<Extra::GenBetaThreadsMessage, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"],["run_id","run_id"]]"#,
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
async fn PinnedOrdinary643AA1A53D3D76E9() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary662A7B4AB2A26469() -> TestResult {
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
        "/v1/agents/history_stores/store_id",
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
        .HistoryStores()
        .PrepareRetrieve("store_id")?;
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
        "GET",
        "/v1/agents/history_stores/store_id",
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
        "GET",
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary685FA6DB20ABAB09() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageCostsRequest =
        serde_json::from_str(r#"{"start_time":1796256000}"#)?;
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
        serde_json::from_str(r#"[["start_time","1796256000"]]"#)?,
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
        serde_json::from_str(r#"[["start_time","1796256000"]]"#)?,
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
        serde_json::from_str(r#"[["start_time","1796256000"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6922CD509AFEC98C() -> TestResult {
    let params: Indexed::GenBetaResponsesCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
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
            r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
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
            r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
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
            r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6A7B2E941E88FC8A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.completions.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test.","best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"n":1,"presence_penalty":-2,"seed":0,"stop":"\n","stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
    )?;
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
        serde_json::from_str(
            r#"{"model":"gpt-3.5-turbo-instruct","stream":false,"prompt":"This is a test.","best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"n":1,"presence_penalty":-2,"seed":0,"stop":"\n","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
        )?,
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
        serde_json::from_str(
            r#"{"model":"gpt-3.5-turbo-instruct","stream":false,"prompt":"This is a test.","best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"n":1,"presence_penalty":-2,"seed":0,"stop":"\n","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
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
        serde_json::from_str(
            r#"{"model":"gpt-3.5-turbo-instruct","stream":false,"prompt":"This is a test.","best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"n":1,"presence_penalty":-2,"seed":0,"stop":"\n","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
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
async fn PinnedOrdinary6ADAEA9768E6BBD2() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"project.model_permissions.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ModelPermissions()
        .Delete("project_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.model_permissions.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/model_permissions",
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
        .ModelPermissions()
        .PrepareDelete("project_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectModelPermissionsDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.model_permissions.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/model_permissions",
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectModelPermissionsDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"project.model_permissions.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/model_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6E9AE3358CBD4085() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws"}"#,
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
            r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws"}"#,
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
            r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws"}"#,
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
            r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary709585004C27514F() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsDataRetentionUpdateRequest =
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"object":"project.data_retention","type":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .DataRetention()
        .Update("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .DataRetention()
        .PrepareUpdate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectDataRetention = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?,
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectDataRetention =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary72B2E35F70ED3B8A() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"object":"project.data_retention","type":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .DataRetention()
        .Retrieve("project_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/data_retention",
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
        .DataRetention()
        .PrepareRetrieve("project_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectDataRetention = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/data_retention",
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectDataRetention =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"object":"project.data_retention","type":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/data_retention",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary74A709B7433E4142() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.retrieve")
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
        r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Retrieve("eval_id", "run_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().PrepareRetrieve("eval_id", "run_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalsRunRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id",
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
    let decoded: Indexed::GenEvalsRunRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id/runs/run_id",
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
async fn PinnedOrdinary75C25760AA61BFB4() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.steps.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsStepsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Steps()
        .List("thread_id", "run_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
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
            .Steps()
            .PrepareList("thread_id", "run_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaThreadsRunsRunStep, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps",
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
    let decoded: IndexedPage<Extra::GenBetaThreadsRunsRunStep, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps",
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
async fn PinnedOrdinary77AF633263CEA765() -> TestResult {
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
        .Update("thread_id", "message_id", &params)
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
        "/v1/threads/thread_id/messages/message_id",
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
async fn PinnedOrdinary7A2E2AF28057CD72() -> TestResult {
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
        .Retrieve("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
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
        .Health()
        .AlertRules()
        .PrepareRetrieve("alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7")?;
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
        "GET",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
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
        "GET",
        "/v1/organization/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7DED55C7F085B39A() -> TestResult {
    let params: Admin::GenAdminOrganizationUsersRolesListRequest =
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8129D1E8627570C3() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsUpdateRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"{}"#)?,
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
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary83B2F7D8416E6EA7() -> TestResult {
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
        .Retrieve("alert_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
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
        .PrepareRetrieve("alert_id")?;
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
        "GET",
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
        "GET",
        "/v1/organization/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary86C3BCDD945953C9() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Retrieve("user_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Users()
        .PrepareRetrieve("user_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationUser = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationUser =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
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
async fn PinnedOrdinary8A0D47C496F2C0B0() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksTestRequest =
        serde_json::from_str(r#"{"event_type":"safety.warning_issued"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .Test("whe_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"safety.warning_issued"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareTest("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookTestResult = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"safety.warning_issued"}"#)?,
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
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookTestResult =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"safety.warning_issued"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8A97FB9FB4D03ACF() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Conversations().Retrieve("conv_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Conversations().PrepareRetrieve("conv_123")?;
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
        "GET",
        "/v1/conversations/conv_123",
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
async fn PinnedOrdinary8C25AFA68AE0B0DC() -> TestResult {
    let params: Extra::GenLiveSessionsForkRequest =
        serde_json::from_str(r#"{"transport":{"sdp":"x","type":"webrtc"}}"#)?;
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
        serde_json::from_str(r#"{"transport":{"sdp":"x","type":"webrtc"}}"#)?,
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
        serde_json::from_str(r#"{"transport":{"sdp":"x","type":"webrtc"}}"#)?,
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
        serde_json::from_str(r#"{"transport":{"sdp":"x","type":"webrtc"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8D58C86C3447AE6C() -> TestResult {
    let params: Extra::GenBetaAgentsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgent, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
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
    let decoded: IndexedPage<Extra::GenBetaAgent, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary90311268CDF23AB3() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsCreateRequest = serde_json::from_str(
        r#"{"name":"name","external_key_id":"external_key_id","geography":"geography","residency":"GLOBAL"}"#,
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
        .Create(&params)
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
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","external_key_id":"external_key_id","geography":"geography","residency":"GLOBAL"}"#,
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
        .PrepareCreate(&params)?;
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
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","external_key_id":"external_key_id","geography":"geography","residency":"GLOBAL"}"#,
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
        "/v1/organization/projects",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","external_key_id":"external_key_id","geography":"geography","residency":"GLOBAL"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary931D351FE97825AC() -> TestResult {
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
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .List("thread_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let decoded: IndexedPage<Extra::GenBetaThreadsRun, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaThreadsRun, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary97191BDA0F94DF68() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsCreateRequest =
        serde_json::from_str(r#"{"environment":{"type":"openai_hosted"}}"#)?;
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
        serde_json::from_str(r#"{"environment":{"type":"openai_hosted"}}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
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
        serde_json::from_str(r#"{"environment":{"type":"openai_hosted"}}"#)?,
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
async fn PinnedOrdinary995786FE53EE96E9() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksCreateRequest = serde_json::from_str(
        r#"{"event_types":["safety.warning_issued"],"name":"Safety warnings","url":"https://example.com/openai/webhooks"}"#,
    )?;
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
        .Create(&params)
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
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["safety.warning_issued"],"name":"Safety warnings","url":"https://example.com/openai/webhooks"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareCreate(&params)?;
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
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["safety.warning_issued"],"name":"Safety warnings","url":"https://example.com/openai/webhooks"}"#,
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
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["safety.warning_issued"],"name":"Safety warnings","url":"https://example.com/openai/webhooks"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9AD071D82BEEB941() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendLimitUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["string"],"subject_prefix":"subject_prefix"}}"#,
    )?;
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
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","threshold_amount":1,"notification_channel":{"type":"email","recipients":["string"],"subject_prefix":"subject_prefix"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9D2582199BA6A261() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"skill.version.deleted","version":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Skills()
        .Versions()
        .Delete("skill_123", "version")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"skill.version.deleted","version":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("skill_123", "version")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenSkillsDeletedSkillVersion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"skill.version.deleted","version":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Extra::GenSkillsDeletedSkillVersion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"skill.version.deleted","version":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/skill_123/versions/version",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9DA8DF4E9199C41F() -> TestResult {
    let params: Extra::GenContainersFilesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA00220A06751F947() -> TestResult {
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
        .Retrieve("project_id", "alert_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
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
        .SpendAlerts()
        .PrepareRetrieve("project_id", "alert_id")?;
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
        "GET",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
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
        "GET",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA113F92E1ABB3854() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"webhook_endpoint.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().Delete("whe_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"webhook_endpoint.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareDelete("whe_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksDeletedWebhookEndpoint = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"webhook_endpoint.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Extra::GenWebhooksDeletedWebhookEndpoint =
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
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA1E32CC1B26251DC() -> TestResult {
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
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["status","queued"]]"#,
        )?,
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
async fn PinnedOrdinaryA30017AB3538B4CC() -> TestResult {
    let params: Admin::GenAdminOrganizationAuditLogsListRequest = serde_json::from_str(
        r#"{"actor_emails":["string"],"actor_ids":["string"],"after":"after","before":"before","effective_at":{"gt":0,"gte":0,"lt":0,"lte":0},"event_types":["api_key.created"],"limit":0,"project_ids":["string"],"resource_ids":["string"],"tenant_only":true}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .AuditLogs()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(
            r#"[["actor_emails","string"],["actor_ids","string"],["after","after"],["before","before"],["effective_at[gt]","0"],["effective_at[gte]","0"],["effective_at[lt]","0"],["effective_at[lte]","0"],["event_types","api_key.created"],["limit","0"],["project_ids","string"],["resource_ids","string"],["tenant_only","true"]]"#,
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
        .AuditLogs()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationAuditLogListResponse, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(
            r#"[["actor_emails","string"],["actor_ids","string"],["after","after"],["before","before"],["effective_at[gt]","0"],["effective_at[gte]","0"],["effective_at[lt]","0"],["effective_at[lte]","0"],["event_types","api_key.created"],["limit","0"],["project_ids","string"],["resource_ids","string"],["tenant_only","true"]]"#,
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
    let decoded: IndexedPage<Admin::GenAdminOrganizationAuditLogListResponse, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(
            r#"[["actor_emails","string"],["actor_ids","string"],["after","after"],["before","before"],["effective_at[gt]","0"],["effective_at[gte]","0"],["effective_at[lt]","0"],["effective_at[lte]","0"],["event_types","api_key.created"],["limit","0"],["project_ids","string"],["resource_ids","string"],["tenant_only","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA55D3921593D8863() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalStorageCreateRequest = serde_json::from_str(
        r#"{"project_id":"proj_123","provider":{"bucket":"bucket","role_arn":"role_arn","type":"aws"}}"#,
    )?;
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
        .Create(&params)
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
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"project_id":"proj_123","provider":{"bucket":"bucket","role_arn":"role_arn","type":"aws"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareCreate(&params)?;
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
        "/v1/organization/external_storage",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"project_id":"proj_123","provider":{"bucket":"bucket","role_arn":"role_arn","type":"aws"}}"#,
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
async fn PinnedOrdinaryA781C4765EED0BA7() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageAudioTranscriptionsRequest = serde_json::from_str(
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
        .AudioTranscriptions(&params)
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
        "/v1/organization/usage/audio_transcriptions",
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
        .PrepareAudioTranscriptions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageAudioTranscriptionsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageAudioTranscriptionsResponse =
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
async fn PinnedOrdinaryAA09BF9B432BCDA0() -> TestResult {
    let params: Admin::GenAdminOrganizationRolesUpdateRequest = serde_json::from_str(r#"{}"#)?;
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
        .Update("role_id", &params)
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
        "/v1/organization/roles/role_id",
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
        .Roles()
        .PrepareUpdate("role_id", &params)?;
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
        "/v1/organization/roles/role_id",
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
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryAC7A849E87FAE21C() -> TestResult {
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
        .Retrieve("thread_id", "message_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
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
    let decoded: Extra::GenBetaThreadsMessage = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryAFFF03A3B95AE8E1() -> TestResult {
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
        .Retrieve("project_id", "service_account_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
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
        .ServiceAccounts()
        .PrepareRetrieve("project_id", "service_account_id")?;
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
        "GET",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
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
        "GET",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB1D0B43C9E306E8F() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once","metadata":{}}"#,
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
            r#"{"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once","metadata":{},"run_at":1}"#,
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
            r#"{"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once","metadata":{},"run_at":1}"#,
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
            r#"{"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once","metadata":{},"run_at":1}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB4240487415A4121() -> TestResult {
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
        .Projects()
        .Roles()
        .Delete("project_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"role.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("project_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsRoleDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"role.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Admin::GenAdminOrganizationProjectsRoleDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"role.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/project_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB691F14C6AE75545() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.delete")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"assistant.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().Delete("assistant_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"assistant.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Assistants().PrepareDelete("assistant_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAssistantDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"assistant.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/assistants/assistant_id",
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
    let decoded: Extra::GenBetaAssistantDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"assistant.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/assistants/assistant_id",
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
async fn PinnedOrdinaryB90BBE3D579D38D1() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .ApiKeys()
        .Create("project_id", "service_account_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id/api_keys",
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
        .ApiKeys()
        .PrepareCreate("project_id", "service_account_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id/api_keys",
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
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryBC109E6D80D3E18B() -> TestResult {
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
        .Retrieve("invite_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"accepted_at":1,"created_at":1,"email":"fixture","expires_at":1,"id":"fixture","object":"organization.invite","projects":[{"id":"fixture","role":"member"}],"role":"owner","status":"accepted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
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
        .PrepareRetrieve("invite_id")?;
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
        "GET",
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
        "GET",
        "/v1/organization/invites/invite_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryBFD197678BCAF590() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesListRequest =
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC16D22B67746C005() -> TestResult {
    let params: Admin::GenAdminOrganizationInvitesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC2D69A97C0C6CAD3() -> TestResult {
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
        .Retrieve("environment_template_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareRetrieve("environment_template_id")?;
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
        "GET",
        "/v1/agents/environments/templates/environment_template_id",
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
async fn PinnedOrdinaryC4A1EE4612B25FCA() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresCreateRequest =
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
        .MemoryStores()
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
        "/v1/agents/memory_stores",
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
        .MemoryStores()
        .PrepareCreate(&params)?;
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
        "/v1/agents/memory_stores",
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
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC58EA05F9F41A97A() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsUpdateRequest = serde_json::from_str(
        r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"type":"new_session","agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"agent_id":"agent_id","metadata":{"foo":"string"},"vault_ids":["string"]},"timezone":"x"}"#,
    )?;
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
        .Update("automation_id", &params)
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
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"type":"new_session","agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"agent_id":"agent_id","metadata":{"foo":"string"},"vault_ids":["string"]},"timezone":"x"}"#,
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
        .PrepareUpdate("automation_id", &params)?;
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
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"type":"new_session","agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"agent_id":"agent_id","metadata":{"foo":"string"},"vault_ids":["string"]},"timezone":"x"}"#,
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
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"x","metadata":{"foo":"string"},"name":"x","run_at":0,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user","type":"message"}],"type":"new_session","agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"instructions":"instructions","model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}]},"agent_id":"agent_id","metadata":{"foo":"string"},"vault_ids":["string"]},"timezone":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC5D6023452B6BEE5() -> TestResult {
    let params: Extra::GenBetaAgentsUpdateRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"{}"#)?,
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
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC76E7E648A89D788() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsCertificatesDeactivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .Deactivate("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareDeactivate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<Admin::GenAdminOrganizationProjectsCertificateDeactivateResponse> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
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
    let decoded: IndexedList<Admin::GenAdminOrganizationProjectsCertificateDeactivateResponse> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/deactivate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC81CDBBB3E758CA8() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsGroupsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC9F9C3A850930DA3() -> TestResult {
    let params: Admin::GenAdminOrganizationTextWatermarkingUpdateRequest =
        serde_json::from_str(r#"{"enabled_model_ids":["string"]}"#)?;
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
        serde_json::from_str(r#"{"enabled_model_ids":["string"]}"#)?,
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
        serde_json::from_str(r#"{"enabled_model_ids":["string"]}"#)?,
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
        serde_json::from_str(r#"{"enabled_model_ids":["string"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCC8751A18299BA72() -> TestResult {
    let params: Extra::GenBetaChatkitSessionsCreateRequest =
        serde_json::from_str(r#"{"user":"x","workflow":{"id":"id"}}"#)?;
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
        serde_json::from_str(r#"{"user":"x","workflow":{"id":"id"}}"#)?,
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
        serde_json::from_str(r#"{"user":"x","workflow":{"id":"id"}}"#)?,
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
        serde_json::from_str(r#"{"user":"x","workflow":{"id":"id"}}"#)?,
        serde_json::from_str(r#""chatkit_beta=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCE4305DE8756DD66() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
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
        .Update("project_id", "user_id", &params)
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
        "/v1/organization/projects/project_id/users/user_id",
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
        .Users()
        .PrepareUpdate("project_id", "user_id", &params)?;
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
        "/v1/organization/projects/project_id/users/user_id",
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
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCEDDAB9190A8EED2() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD207CE5F31C309EC() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD442C514A969E74E() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresUpdateRequest =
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
        "/v1/agents/history_stores/store_id",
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
        .PrepareUpdate("store_id", &params)?;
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
        "/v1/agents/history_stores/store_id",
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
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD61F19E3B3816FB9() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"skill.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Skills().Delete("skill_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"skill.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Skills().PrepareDelete("skill_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenDeletedSkill = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"skill.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Extra::GenDeletedSkill =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"skill.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD789593913C9442F() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"project.spend_alert.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Delete("project_id", "alert_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"project.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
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
        .SpendAlerts()
        .PrepareDelete("project_id", "alert_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlertDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"project.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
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
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlertDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"project.spend_alert.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD9D03787C2236B17() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Containers()
        .Files()
        .Retrieve("container_id", "file_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files/file_id",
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
        .PrepareRetrieve("container_id", "file_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenContainersFileRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files/file_id",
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
    let decoded: Extra::GenContainersFileRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"container_id":"fixture","created_at":1,"id":"fixture","object":"container.file","path":"fixture","source":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDCBD606776AB6FCD() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendLimitUpdateRequest =
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?;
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
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?,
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
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDD9C35B17399A0EE() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsListRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDF2C0D0A9DFB00A8() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.retrieve")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().Retrieve("assistant_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Assistants().PrepareRetrieve("assistant_id")?;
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
        "GET",
        "/v1/assistants/assistant_id",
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
        "GET",
        "/v1/assistants/assistant_id",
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
async fn PinnedOrdinaryDFC5B913F0924FB0() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageAudioSpeechesRequest = serde_json::from_str(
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
        .AudioSpeeches(&params)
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
        "/v1/organization/usage/audio_speeches",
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
        .PrepareAudioSpeeches(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageAudioSpeechesResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageAudioSpeechesResponse =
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
async fn PinnedOrdinaryE1AB5B5A30F138B9() -> TestResult {
    let params: Indexed::GenConversationsItemsRetrieveRequest = serde_json::from_str(r#"{}"#)?;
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
    let decoded: Value = serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"fixture":true}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE34DA1F834CB047A() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresNotesUpdateRequest =
        serde_json::from_str(r#"{"content":"content","expected_revision":0}"#)?;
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
        .Update("store_id", "note_id", &params)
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
        "/v1/agents/memory_stores/store_id/notes/note_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"content","expected_revision":0}"#)?,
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
        .PrepareUpdate("store_id", "note_id", &params)?;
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
        "/v1/agents/memory_stores/store_id/notes/note_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"content","expected_revision":0}"#)?,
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
        "/v1/agents/memory_stores/store_id/notes/note_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"content","expected_revision":0}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE4710BB97254C4CA() -> TestResult {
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
        .Delete("external_key_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("external_key_id")?;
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
        "DELETE",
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
        "DELETE",
        "/v1/organization/external_keys/external_key_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE59DEC552495DCB1() -> TestResult {
    let params: Extra::GenSkillsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE6E54B651901AC71() -> TestResult {
    let params: Extra::GenWebhooksRotateSecretRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().RotateSecret("whe_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareRotateSecret("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEndpointWithSecret = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/rotate_secret",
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
    let decoded: Extra::GenWebhooksWebhookEndpointWithSecret =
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
        "/v1/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE822309998368C73() -> TestResult {
    let params: Indexed::GenBetaResponsesRetrieveRequest = serde_json::from_str(r#"{}"#)?;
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
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEAC7E745B1D0747B() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsRequest =
        serde_json::from_str(
            r#"{"start_time":0,"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"page":"page","project_ids":["string"]}"#,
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
        .CodeInterpreterSessions(&params)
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
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(
            r#"[["start_time","0"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"]]"#,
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
        .PrepareCodeInterpreterSessions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(
            r#"[["start_time","0"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"]]"#,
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
    let decoded: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsResponse =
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
        "/v1/organization/usage/code_interpreter_sessions",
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
async fn PinnedOrdinaryEBB5210E2ED778E3() -> TestResult {
    let params: Admin::GenAdminOrganizationHealthAlertRulesCreateRequest = serde_json::from_str(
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
        "/v1/organization/health/alert_rules",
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
async fn PinnedOrdinaryEDF77D6D9501BB77() -> TestResult {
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
        .Retrieve("session_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id",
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
        .PrepareRetrieve("session_id")?;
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
        "GET",
        "/v1/agents/sessions/session_id",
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
        "GET",
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEF857CF72C90DB1A() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesDeactivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Deactivate(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareDeactivate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<Admin::GenAdminOrganizationCertificateDeactivateResponse> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedList<Admin::GenAdminOrganizationCertificateDeactivateResponse> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.certificate"}],"object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinaryF036B46F6945EA64() -> TestResult {
    let params: Extra::GenSkillsUpdateRequest =
        serde_json::from_str(r#"{"default_version":"default_version"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Skills().Update("skill_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"default_version":"fixture","description":"fixture","id":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default_version":"default_version"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Skills().PrepareUpdate("skill_123", &params)?;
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
        "POST",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default_version":"default_version"}"#)?,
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
        "POST",
        "/v1/skills/skill_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default_version":"default_version"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF43DC56643E90742() -> TestResult {
    let params: Admin::GenAdminOrganizationUsersListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF90A4464D87C6088() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresSessionsListRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFADC31ECCD7C97F1() -> TestResult {
    let params: Admin::GenAdminOrganizationInvitesCreateRequest =
        serde_json::from_str(r#"{"email":"email","role":"reader"}"#)?;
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
        serde_json::from_str(r#"{"email":"email","role":"reader"}"#)?,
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
        serde_json::from_str(r#"{"email":"email","role":"reader"}"#)?,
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
        serde_json::from_str(r#"{"email":"email","role":"reader"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFC2C33059AC3D08E() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"group.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Delete("group_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"group.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("group_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"group.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: Admin::GenAdminOrganizationGroupDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"group.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/groups/group_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFEB626C82F9A2D6B() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Conversations()
        .Items()
        .Delete("conv_123", "msg_abc")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareDelete("conv_123", "msg_abc")?;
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
        "DELETE",
        "/v1/conversations/conv_123/items/msg_abc",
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
async fn PinnedOrdinaryFFC843D5CE723B70() -> TestResult {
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
        .Health()
        .Alerts()
        .Retrieve("alert_id")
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
        "/v1/organization/health/alerts/alert_id",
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
        .Health()
        .Alerts()
        .PrepareRetrieve("alert_id")?;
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
        "/v1/organization/health/alerts/alert_id",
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
        "/v1/organization/health/alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
