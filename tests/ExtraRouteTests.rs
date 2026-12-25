// Generated native loopback route/request/response tests.
#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::ExtraResources::*;
use serde_json::Value;

#[path = "IndexedSupport/ExtraChecks.rs"]
mod ExtraChecks;
#[tokio::test]
async fn PinnedBetaAgentsAutomationsCreateRoute() -> TestResult {
    let params: GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"expression":"fixture","name":"fixture","target":{"fixture":true},"timezone":"fixture","type":"periodic","metadata":{"fixture":"fixture"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Automations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"fixture","name":"fixture","target":{"fixture":true},"timezone":"fixture","type":"periodic","metadata":{"fixture":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"fixture","name":"fixture","target":{"fixture":true},"timezone":"fixture","type":"periodic","metadata":{"fixture":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"fixture","name":"fixture","target":{"fixture":true},"timezone":"fixture","type":"periodic","metadata":{"fixture":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsCreateOnceVariant() -> TestResult {
    let params: GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"name":"fixture","run_at":1,"target":{"fixture":true},"type":"once","metadata":{"fixture":"fixture"}}"#,
    )?;
    let mock = Mock::New(
        r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
    )?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Automations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","run_at":1,"target":{"fixture":true},"type":"once","metadata":{"fixture":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"agent.automation.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Delete("fixture-automation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"agent.automation.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareDelete("fixture-automation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsInvocationsCreateRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .Create("fixture-automation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareCreate("fixture-automation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsInvocationsListRoute() -> TestResult {
    let params: GenBetaAgentsAutomationsInvocationsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .List("fixture-automation_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareList("fixture-automation_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsInvocationsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .Retrieve("fixture-automation_id/+", "fixture-invocation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations/fixture-invocation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareRetrieve("fixture-automation_id/+", "fixture-invocation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations/fixture-invocation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B/invocations/fixture-invocation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsListRoute() -> TestResult {
    let params: GenBetaAgentsAutomationsListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"order":"asc","session_id":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Automations().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["session_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().Automations().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["session_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["session_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsPauseRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Pause("fixture-automation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .PreparePause("fixture-automation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsResumeRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Resume("fixture-automation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareResume("fixture-automation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Retrieve("fixture-automation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareRetrieve("fixture-automation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsAutomationsUpdateRoute() -> TestResult {
    let params: GenBetaAgentsAutomationsUpdateRequest = serde_json::from_str(
        r#"{"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","run_at":1,"target":{"fixture":true},"timezone":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Automations()
        .Update("fixture-automation_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","run_at":1,"target":{"fixture":true},"timezone":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareUpdate("fixture-automation_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","run_at":1,"target":{"fixture":true},"timezone":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/fixture-automation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","run_at":1,"target":{"fixture":true},"timezone":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsCreateRoute() -> TestResult {
    let params: GenBetaAgentsCreateRequest = serde_json::from_str(
        r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"agent.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Delete("fixture-agent_id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"agent.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().PrepareDelete("fixture-agent_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsCreateRoute() -> TestResult {
    let params: GenBetaAgentsEnvironmentsCreateRequest = serde_json::from_str(
        r#"{"environment":{"type":"openai_hosted","capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"environment_template_id":"fixture","files":[{"fixture":true}],"network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"fixture":true}],"setup_commands":[{"fixture":true}],"skills":[{"fixture":true}]},"vault_ids":["fixture"],"idempotency_key":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","files":[{"fixture":true}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","files":[{"fixture":true}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"environment":{"type":"openai_hosted","capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"environment_template_id":"fixture","files":[{"fixture":true}],"network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"fixture":true}],"setup_commands":[{"fixture":true}],"skills":[{"fixture":true}]},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#""fixture""#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"environment":{"type":"openai_hosted","capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"environment_template_id":"fixture","files":[{"fixture":true}],"network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"fixture":true}],"setup_commands":[{"fixture":true}],"skills":[{"fixture":true}]},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#""fixture""#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"environment":{"type":"openai_hosted","capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"environment_template_id":"fixture","files":[{"fixture":true}],"network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"fixture":true}],"setup_commands":[{"fixture":true}],"skills":[{"fixture":true}]},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#""fixture""#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsFilesCreateRoute() -> TestResult {
    let params: GenBetaAgentsEnvironmentsFilesCreateRequest =
        serde_json::from_str(r#"{"file_id":"fixture","path":"fixture","type":"file_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Create("fixture-environment_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/fixture-environment_id%2F%2B/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"fixture","path":"fixture","type":"file_id"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .PrepareCreate("fixture-environment_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/fixture-environment_id%2F%2B/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"fixture","path":"fixture","type":"file_id"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/fixture-environment_id%2F%2B/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"fixture","path":"fixture","type":"file_id"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsFilesCreateInlineVariant() -> TestResult {
    let params: GenBetaAgentsEnvironmentsFilesCreateRequest =
        serde_json::from_str(r#"{"data":"fixture","path":"fixture","type":"inline"}"#)?;
    let mock = Mock::New(
        r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
    )?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Create("fixture-environment_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/fixture-environment_id%2F%2B/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"data":"fixture","path":"fixture","type":"inline"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsFilesListRoute() -> TestResult {
    let params: GenBetaAgentsEnvironmentsFilesListRequest =
        serde_json::from_str(r#"{"limit":1,"order":"asc","page":"fixture","path":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .List("fixture-environment_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/fixture-environment_id%2F%2B/files",
        serde_json::from_str(
            r#"[["limit","1"],["order","asc"],["page","fixture"],["path","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .PrepareList("fixture-environment_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/fixture-environment_id%2F%2B/files",
        serde_json::from_str(
            r#"[["limit","1"],["order","asc"],["page","fixture"],["path","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/fixture-environment_id%2F%2B/files",
        serde_json::from_str(
            r#"[["limit","1"],["order","asc"],["page","fixture"],["path","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsListRoute() -> TestResult {
    let params: GenBetaAgentsEnvironmentsListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"order":"asc","type":"openai_hosted"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","files":[{"fixture":true}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Environments().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","files":[{"fixture":true}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["type","openai_hosted"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().Environments().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["type","openai_hosted"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["type","openai_hosted"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","files":[{"fixture":true}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Retrieve("fixture-environment_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","files":[{"fixture":true}],"object":"agent.environment","plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"status":"pending","type":"openai_hosted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/fixture-environment_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .PrepareRetrieve("fixture-environment_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/fixture-environment_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/fixture-environment_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsTemplatesCreateRoute() -> TestResult {
    let params: GenBetaAgentsEnvironmentsTemplatesCreateRequest = serde_json::from_str(
        r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsTemplatesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"agent.environment.template.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Delete("fixture-environment_template_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"agent.environment.template.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareDelete("fixture-environment_template_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsTemplatesListRoute() -> TestResult {
    let params: GenBetaAgentsEnvironmentsTemplatesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsTemplatesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Retrieve("fixture-environment_template_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareRetrieve("fixture-environment_template_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsEnvironmentsTemplatesUpdateRoute() -> TestResult {
    let params: GenBetaAgentsEnvironmentsTemplatesUpdateRequest = serde_json::from_str(
        r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Update("fixture-environment_template_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1,"desktop":{"enabled":true}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareUpdate("fixture-environment_template_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/fixture-environment_template_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"desktop":{"enabled":true},"env":{"fixture":"fixture"},"files":[{"fixture":true}],"name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"],"blocked_domains":["fixture"]},"packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","source":{"fixture":true},"type":"inline"}],"setup_commands":[{"command":"fixture","cwd":"fixture"}],"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsHistoryStoresCreateRoute() -> TestResult {
    let params: GenBetaAgentsHistoryStoresCreateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsHistoryStoresDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Delete("fixture-store_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"id":"fixture","deleted":true}"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareDelete("fixture-store_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsHistoryStoresListRoute() -> TestResult {
    let params: GenBetaAgentsHistoryStoresListRequest =
        serde_json::from_str(r#"{"limit":1,"page":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().HistoryStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsHistoryStoresRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Retrieve("fixture-store_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareRetrieve("fixture-store_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsHistoryStoresSessionsListRoute() -> TestResult {
    let params: GenBetaAgentsHistoryStoresSessionsListRequest =
        serde_json::from_str(r#"{"limit":1,"page":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Sessions()
        .List("fixture-store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/fixture-store_id%2F%2B/sessions",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Sessions()
        .PrepareList("fixture-store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/fixture-store_id%2F%2B/sessions",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores/fixture-store_id%2F%2B/sessions",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsHistoryStoresUpdateRoute() -> TestResult {
    let params: GenBetaAgentsHistoryStoresUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Update("fixture-store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareUpdate("fixture-store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsListRoute() -> TestResult {
    let params: GenBetaAgentsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresCreateRoute() -> TestResult {
    let params: GenBetaAgentsMemoryStoresCreateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresListRoute() -> TestResult {
    let params: GenBetaAgentsMemoryStoresListRequest =
        serde_json::from_str(r#"{"limit":1,"page":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().MemoryStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().MemoryStores().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[["limit","1"],["page","fixture"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresNotesCreateRoute() -> TestResult {
    let params: GenBetaAgentsMemoryStoresNotesCreateRequest =
        serde_json::from_str(r#"{"content":"fixture","path":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","content":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .Create("fixture-store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","content":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"fixture","path":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .PrepareCreate("fixture-store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"fixture","path":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"fixture","path":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresNotesDeleteRoute() -> TestResult {
    let params: GenBetaAgentsMemoryStoresNotesDeleteRequest =
        serde_json::from_str(r#"{"expected_revision":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .Delete("fixture-store_id/+", "fixture-note_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"id":"fixture","deleted":true}"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[["expected_revision","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .PrepareDelete("fixture-store_id/+", "fixture-note_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[["expected_revision","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[["expected_revision","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresNotesListRoute() -> TestResult {
    let params: GenBetaAgentsMemoryStoresNotesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .List("fixture-store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .PrepareList("fixture-store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresNotesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","content":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .Retrieve("fixture-store_id/+", "fixture-note_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","content":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .PrepareRetrieve("fixture-store_id/+", "fixture-note_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresNotesUpdateRoute() -> TestResult {
    let params: GenBetaAgentsMemoryStoresNotesUpdateRequest =
        serde_json::from_str(r#"{"content":"fixture","expected_revision":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","content":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .Update("fixture-store_id/+", "fixture-note_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","content":"fixture","created_at":1,"path":"fixture","revision":1,"updated_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"fixture","expected_revision":1}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Notes()
        .PrepareUpdate("fixture-store_id/+", "fixture-note_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"fixture","expected_revision":1}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B/notes/fixture-note_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"fixture","expected_revision":1}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Retrieve("fixture-store_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .PrepareRetrieve("fixture-store_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsMemoryStoresUpdateRoute() -> TestResult {
    let params: GenBetaAgentsMemoryStoresUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Update("fixture-store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .MemoryStores()
        .PrepareUpdate("fixture-store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/fixture-store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Retrieve("fixture-agent_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .PrepareRetrieve("fixture-agent_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsArtifactsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"agent.session.artifact.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .Delete("fixture-session_id/+", "fixture-artifact_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"agent.session.artifact.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts/fixture-artifact_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .PrepareDelete("fixture-session_id/+", "fixture-artifact_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts/fixture-artifact_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts/fixture-artifact_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsArtifactsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsArtifactsListRequest = serde_json::from_str(
        r#"{"after":"fixture","environment_id":"fixture","limit":1,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"environment_id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .List("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"environment_id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts",
        serde_json::from_str(
            r#"[["after","fixture"],["environment_id","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .PrepareList("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts",
        serde_json::from_str(
            r#"[["after","fixture"],["environment_id","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts",
        serde_json::from_str(
            r#"[["after","fixture"],["environment_id","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsArtifactsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"environment_id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .Retrieve("fixture-session_id/+", "fixture-artifact_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"environment_id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts/fixture-artifact_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .PrepareRetrieve("fixture-session_id/+", "fixture-artifact_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts/fixture-artifact_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/artifacts/fixture-artifact_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsCreateRoute() -> TestResult {
    let params: GenBetaAgentsSessionsCreateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"agent":{"id":"fixture","compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"fixture":true},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1},"agent_id":"fixture","environment":{"fixture":true},"events":[{"fixture":true}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"fixture","metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["fixture"],"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Sessions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"access_programs":{"cyber":"standard"},"agent":{"id":"fixture","compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"fixture":true},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1},"agent_id":"fixture","environment":{"fixture":true},"events":[{"fixture":true}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"fixture","metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().Sessions().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"access_programs":{"cyber":"standard"},"agent":{"id":"fixture","compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"fixture":true},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1},"agent_id":"fixture","environment":{"fixture":true},"events":[{"fixture":true}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"fixture","metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"access_programs":{"cyber":"standard"},"agent":{"id":"fixture","compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"fixture":true},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1},"agent_id":"fixture","environment":{"fixture":true},"events":[{"fixture":true}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"fixture","metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"agent.session.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Delete("fixture-session_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"agent.session.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .PrepareDelete("fixture-session_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsEventsCreateRoute() -> TestResult {
    let params: GenBetaAgentsSessionsEventsCreateRequest =
        serde_json::from_str(r#"{"events":[{"fixture":true}],"idempotency_key":"fixture"}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Beta()
        .Agents()
        .Sessions()
        .Events()
        .Create("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/fixture-session_id%2F%2B/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"events":[{"fixture":true}]}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "*/*",
            serde_json::from_str::<Option<String>>(r#""fixture""#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Events()
        .PrepareCreate("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/fixture-session_id%2F%2B/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"events":[{"fixture":true}]}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "*/*",
            serde_json::from_str::<Option<String>>(r#""fixture""#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/fixture-session_id%2F%2B/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"events":[{"fixture":true}]}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "*/*",
            serde_json::from_str::<Option<String>>(r#""fixture""#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsItemsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsItemsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .List("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .PrepareList("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsListRequest = serde_json::from_str(
        r#"{"after":"fixture","agent_id":"fixture","fleet_id":"fixture","limit":1,"metadata":{"fixture":"fixture"},"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Sessions().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions",
        serde_json::from_str(
            r#"[["after","fixture"],["agent_id","fixture"],["fleet_id","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().Sessions().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions",
        serde_json::from_str(
            r#"[["after","fixture"],["agent_id","fixture"],["fleet_id","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions",
        serde_json::from_str(
            r#"[["after","fixture"],["agent_id","fixture"],["fleet_id","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsOutcomeEvaluationsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsOutcomeEvaluationsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .List("fixture-session_id/+", "fixture-outcome_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/outcomes/fixture-outcome_id%2F%2B/evaluations",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .PrepareList("fixture-session_id/+", "fixture-outcome_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/outcomes/fixture-outcome_id%2F%2B/evaluations",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/outcomes/fixture-outcome_id%2F%2B/evaluations",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsOutcomeEvaluationsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .Retrieve(
            "fixture-session_id/+",
            "fixture-outcome_id/+",
            "fixture-evaluation_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/outcomes/fixture-outcome_id%2F%2B/evaluations/fixture-evaluation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .PrepareRetrieve(
            "fixture-session_id/+",
            "fixture-outcome_id/+",
            "fixture-evaluation_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/outcomes/fixture-outcome_id%2F%2B/evaluations/fixture-evaluation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/outcomes/fixture-outcome_id%2F%2B/evaluations/fixture-evaluation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Retrieve("fixture-session_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .PrepareRetrieve("fixture-session_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsSubagentsItemsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsSubagentsItemsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .List("fixture-session_id/+", "fixture-subagent_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .PrepareList("fixture-session_id/+", "fixture-subagent_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsSubagentsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsSubagentsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .List("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .PrepareList("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsSubagentsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Retrieve("fixture-session_id/+", "fixture-subagent_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .PrepareRetrieve("fixture-session_id/+", "fixture-subagent_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsSubagentsTurnsItemsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .List(
            "fixture-session_id/+",
            "fixture-subagent_id/+",
            "fixture-turn_id/+",
            &params,
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns/fixture-turn_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .PrepareList(
            "fixture-session_id/+",
            "fixture-subagent_id/+",
            "fixture-turn_id/+",
            &params,
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns/fixture-turn_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns/fixture-turn_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsSubagentsTurnsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsSubagentsTurnsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .List("fixture-session_id/+", "fixture-subagent_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .PrepareList("fixture-session_id/+", "fixture-subagent_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsSubagentsTurnsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Retrieve(
            "fixture-session_id/+",
            "fixture-subagent_id/+",
            "fixture-turn_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns/fixture-turn_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .PrepareRetrieve(
            "fixture-session_id/+",
            "fixture-subagent_id/+",
            "fixture-turn_id/+",
        )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns/fixture-turn_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/subagents/fixture-subagent_id%2F%2B/turns/fixture-turn_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsTracesListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsTracesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"object":"agent.session.trace","otlp":{"fixture":{"fixture":true}},"session_id":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Traces()
        .List("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"object":"agent.session.trace","otlp":{"fixture":{"fixture":true}},"session_id":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/traces",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Traces()
        .PrepareList("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/traces",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/traces",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsTurnsItemsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsTurnsItemsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .List("fixture-session_id/+", "fixture-turn_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"fixture":true}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns/fixture-turn_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .PrepareList("fixture-session_id/+", "fixture-turn_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns/fixture-turn_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns/fixture-turn_id%2F%2B/items",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsTurnsListRoute() -> TestResult {
    let params: GenBetaAgentsSessionsTurnsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .List("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .PrepareList("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsTurnsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Retrieve("fixture-session_id/+", "fixture-turn_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns/fixture-turn_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .PrepareRetrieve("fixture-session_id/+", "fixture-turn_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns/fixture-turn_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/fixture-session_id%2F%2B/turns/fixture-turn_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsSessionsUpdateRoute() -> TestResult {
    let params: GenBetaAgentsSessionsUpdateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"fixture","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"fixture":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["fixture"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Sessions()
        .Update("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"fixture","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"fixture":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Sessions()
        .PrepareUpdate("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"fixture","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"fixture":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/fixture-session_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"agent":{"model":"fixture","reasoning":{"effort":"none"},"service_tier":"auto","tools":[{"fixture":true}]},"expires_after":{"anchor":"last_active_at","minutes":1},"metadata":{"fixture":"fixture"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"vault_ids":["fixture"]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsUpdateRoute() -> TestResult {
    let params: GenBetaAgentsUpdateRequest = serde_json::from_str(
        r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Update("fixture-agent_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1,"compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .PrepareUpdate("fixture-agent_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/fixture-agent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","compaction":{"async":true},"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"instructions":"fixture","metadata":{"fixture":"fixture"},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsCreateRoute() -> TestResult {
    let params: GenBetaAgentsVaultsCreateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Vaults().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().Vaults().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsCredentialsCreateRoute() -> TestResult {
    let params: GenBetaAgentsVaultsCredentialsCreateRequest = serde_json::from_str(
        r#"{"auth":{"fixture":true},"name":"fixture","metadata":{"fixture":"fixture"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Create("fixture-vault_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"name":"fixture","metadata":{"fixture":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareCreate("fixture-vault_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"name":"fixture","metadata":{"fixture":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"name":"fixture","metadata":{"fixture":"fixture"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsCredentialsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"vault.credential.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Delete("fixture-vault_id/+", "fixture-credential_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"vault.credential.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareDelete("fixture-vault_id/+", "fixture-credential_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsCredentialsListRoute() -> TestResult {
    let params: GenBetaAgentsVaultsCredentialsListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"metadata":{"fixture":"fixture"},"order":"asc","status":{"fixture":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .List("fixture-vault_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"],["status[fixture]","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareList("fixture-vault_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"],["status[fixture]","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"],["status[fixture]","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsCredentialsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Retrieve("fixture-vault_id/+", "fixture-credential_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareRetrieve("fixture-vault_id/+", "fixture-credential_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsCredentialsUpdateRoute() -> TestResult {
    let params: GenBetaAgentsVaultsCredentialsUpdateRequest =
        serde_json::from_str(r#"{"auth":{"fixture":true},"metadata":{"fixture":"fixture"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Update("fixture-vault_id/+", "fixture-credential_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","auth":{"fixture":true},"created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"auth":{"fixture":true},"metadata":{"fixture":"fixture"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareUpdate("fixture-vault_id/+", "fixture-credential_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"auth":{"fixture":true},"metadata":{"fixture":"fixture"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B/credentials/fixture-credential_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"auth":{"fixture":true},"metadata":{"fixture":"fixture"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"vault.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Delete("fixture-vault_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"vault.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .PrepareDelete("fixture-vault_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsListRoute() -> TestResult {
    let params: GenBetaAgentsVaultsListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"metadata":{"fixture":"fixture"},"order":"asc","status":{"fixture":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Agents().Vaults().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"],["status[fixture]","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Agents().Vaults().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"],["status[fixture]","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"],["order","asc"],["status[fixture]","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Retrieve("fixture-vault_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .PrepareRetrieve("fixture-vault_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAgentsVaultsUpdateRoute() -> TestResult {
    let params: GenBetaAgentsVaultsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Agents()
        .Vaults()
        .Update("fixture-vault_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Vaults()
        .PrepareUpdate("fixture-vault_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/fixture-vault_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"fixture"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#""agents=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAssistantsCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.create")
        .expect("exact notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaAssistantsCreateRequest = serde_json::from_str(
        r#"{"model":{"fixture":true},"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Beta().Assistants().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Assistants().PrepareCreate(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAssistantsDeleteRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.delete")
        .expect("exact notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"assistant.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Assistants()
        .Delete("fixture-assistant_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"assistant.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Assistants()
        .PrepareDelete("fixture-assistant_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Beta().Assistants().PrepareDelete("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAssistantsListRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.list")
        .expect("exact notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaAssistantsListRequest =
        serde_json::from_str(r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Beta().Assistants().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Assistants().PrepareList(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAssistantsRetrieveRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.retrieve")
        .expect("exact notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Assistants()
        .Retrieve("fixture-assistant_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Assistants()
        .PrepareRetrieve("fixture-assistant_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Beta().Assistants().PrepareRetrieve("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaAssistantsUpdateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.update")
        .expect("exact notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaAssistantsUpdateRequest = serde_json::from_str(
        r#"{"model":"fixture","description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Assistants()
        .Update("fixture-assistant_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","tools":[{"fixture":true}],"response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Assistants()
        .PrepareUpdate("fixture-assistant_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/fixture-assistant_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","description":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"name":"fixture","reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Assistants()
            .PrepareUpdate("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaChatkitSessionsCancelRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Chatkit()
        .Sessions()
        .Cancel("fixture-session_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions/fixture-session_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Chatkit()
        .Sessions()
        .PrepareCancel("fixture-session_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions/fixture-session_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions/fixture-session_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaChatkitSessionsCreateRoute() -> TestResult {
    let params: GenBetaChatkitSessionsCreateRequest = serde_json::from_str(
        r#"{"user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Chatkit().Sessions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"client_secret":"fixture","expires_at":1,"max_requests_per_1_minute":1,"object":"chatkit.session","rate_limits":{"max_requests_per_1_minute":1},"status":"active","user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Chatkit().Sessions().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chatkit/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"user":"fixture","workflow":{"id":"fixture","state_variables":{"fixture":{"fixture":true}},"tracing":{"enabled":true},"version":"fixture"},"chatkit_configuration":{"automatic_thread_titling":{"enabled":true},"file_upload":{"enabled":true,"max_file_size":1,"max_files":1},"history":{"enabled":true,"recent_threads":1}},"expires_after":{"anchor":"created_at","seconds":1},"rate_limits":{"max_requests_per_1_minute":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaChatkitThreadsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"chatkit.thread.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Chatkit()
        .Threads()
        .Delete("fixture-thread_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"chatkit.thread.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Chatkit()
        .Threads()
        .PrepareDelete("fixture-thread_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaChatkitThreadsListRoute() -> TestResult {
    let params: GenBetaChatkitThreadsListRequest = serde_json::from_str(
        r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc","user":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Chatkit().Threads().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"],["user","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Chatkit().Threads().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"],["user","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"],["user","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaChatkitThreadsListItemsRoute() -> TestResult {
    let params: GenBetaChatkitThreadsListItemsRequest =
        serde_json::from_str(r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Chatkit()
        .Threads()
        .ListItems("fixture-thread_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","attachments":[{"fixture":true}],"content":[{"fixture":true}],"created_at":1,"inference_options":{"fixture":true},"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B/items",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Chatkit()
        .Threads()
        .PrepareListItems("fixture-thread_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B/items",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B/items",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaChatkitThreadsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Chatkit()
        .Threads()
        .Retrieve("fixture-thread_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"object":"chatkit.thread","status":{"fixture":true},"title":"fixture","user":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Chatkit()
        .Threads()
        .PrepareRetrieve("fixture-thread_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chatkit/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""chatkit_beta=v1""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsCreateRequest = serde_json::from_str(
        r#"{"messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Beta().Threads().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Threads().PrepareCreate(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"],"vector_stores":[{"fixture":true}]}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsCreateAndRunRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create_and_run")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsCreateAndRunRequest = serde_json::from_str(
        r#"{"model":{"fixture":true},"assistant_id":"fixture","instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"response_format":{"fixture":true},"temperature":0.5,"thread":{"messages":[{"fixture":true}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"fixture":true},"file_search":{"fixture":true}}},"tool_choice":{"fixture":true},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1},"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Beta().Threads().CreateAndRun(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"assistant_id":"fixture","instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"response_format":{"fixture":true},"temperature":0.5,"thread":{"messages":[{"fixture":true}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"fixture":true},"file_search":{"fixture":true}}},"tool_choice":{"fixture":true},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Threads().PrepareCreateAndRun(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"assistant_id":"fixture","instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"response_format":{"fixture":true},"temperature":0.5,"thread":{"messages":[{"fixture":true}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"fixture":true},"file_search":{"fixture":true}}},"tool_choice":{"fixture":true},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"assistant_id":"fixture","instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"response_format":{"fixture":true},"temperature":0.5,"thread":{"messages":[{"fixture":true}],"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"fixture":true},"file_search":{"fixture":true}}},"tool_choice":{"fixture":true},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsDeleteRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.delete")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"thread.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Delete("fixture-thread_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"thread.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .PrepareDelete("fixture-thread_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Beta().Threads().PrepareDelete("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsMessagesCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.create")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsMessagesCreateRequest = serde_json::from_str(
        r#"{"content":"fixture","role":"user","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"metadata":{"fixture":"value"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Messages()
        .Create("fixture-thread_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"content":"fixture","role":"user","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"metadata":{"fixture":"value"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareCreate("fixture-thread_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"content":"fixture","role":"user","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"metadata":{"fixture":"value"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"content":"fixture","role":"user","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"metadata":{"fixture":"value"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareCreate("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsMessagesDeleteRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.delete")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"thread.message.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Messages()
        .Delete("fixture-thread_id/+", "fixture-message_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"thread.message.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareDelete("fixture-thread_id/+", "fixture-message_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareDelete("", "fixture-message_id/+")
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareDelete("fixture-thread_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsMessagesListRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.list")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsMessagesListRequest = serde_json::from_str(
        r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc","run_id":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Messages()
        .List("fixture-thread_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/messages",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"],["run_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareList("fixture-thread_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/messages",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"],["run_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/messages",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"],["run_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareList("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsMessagesRetrieveRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.retrieve")
            .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Messages()
        .Retrieve("fixture-thread_id/+", "fixture-message_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareRetrieve("fixture-thread_id/+", "fixture-message_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareRetrieve("", "fixture-message_id/+")
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareRetrieve("fixture-thread_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsMessagesUpdateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.update")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsMessagesUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Messages()
        .Update("fixture-thread_id/+", "fixture-message_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Threads().Messages().PrepareUpdate(
        "fixture-thread_id/+",
        "fixture-message_id/+",
        &params,
    )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/messages/fixture-message_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareUpdate("", "fixture-message_id/+", &params)
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareUpdate("fixture-thread_id/+", "", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRetrieveRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.retrieve")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Retrieve("fixture-thread_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .PrepareRetrieve("fixture-thread_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Beta().Threads().PrepareRetrieve("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsCancelRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.cancel")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .Cancel("fixture-thread_id/+", "fixture-run_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareCancel("fixture-thread_id/+", "fixture-run_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareCancel("", "fixture-run_id/+")
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareCancel("fixture-thread_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.create")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsRunsCreateRequest = serde_json::from_str(
        r#"{"model":{"fixture":true},"assistant_id":"fixture","additional_instructions":"fixture","additional_messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1},"include":[{"fixture":true}],"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .Create("fixture-thread_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"assistant_id":"fixture","additional_instructions":"fixture","additional_messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareCreate("fixture-thread_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"assistant_id":"fixture","additional_instructions":"fixture","additional_messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"assistant_id":"fixture","additional_instructions":"fixture","additional_messages":[{"content":{"fixture":true},"role":"user","attachments":[{"fixture":true}],"metadata":{"fixture":"value"}}],"instructions":"fixture","max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":{"fixture":true},"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareCreate("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsListRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.list")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsRunsListRequest =
        serde_json::from_str(r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .List("fixture-thread_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareList("fixture-thread_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareList("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsRetrieveRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.retrieve")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .Retrieve("fixture-thread_id/+", "fixture-run_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareRetrieve("fixture-thread_id/+", "fixture-run_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareRetrieve("", "fixture-run_id/+")
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareRetrieve("fixture-thread_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsStepsListRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.steps.list")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsRunsStepsListRequest = serde_json::from_str(
        r#"{"after":"fixture","before":"fixture","include":[{"fixture":true}],"limit":1,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .Steps()
        .List("fixture-thread_id/+", "fixture-run_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/steps",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Threads().Runs().Steps().PrepareList(
        "fixture-thread_id/+",
        "fixture-run_id/+",
        &params,
    )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/steps",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/steps",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .Steps()
            .PrepareList("", "fixture-run_id/+", &params)
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .Steps()
            .PrepareList("fixture-thread_id/+", "", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsStepsRetrieveRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.steps.retrieve")
            .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsRunsStepsRetrieveRequest =
        serde_json::from_str(r#"{"include":[{"fixture":true}]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .Steps()
        .Retrieve(
            "fixture-thread_id/+",
            "fixture-run_id/+",
            "fixture-step_id/+",
            &params,
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/steps/fixture-step_id%2F%2B",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Threads().Runs().Steps().PrepareRetrieve(
        "fixture-thread_id/+",
        "fixture-run_id/+",
        "fixture-step_id/+",
        &params,
    )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/steps/fixture-step_id%2F%2B",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/steps/fixture-step_id%2F%2B",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .Steps()
            .PrepareRetrieve("", "fixture-run_id/+", "fixture-step_id/+", &params)
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .Steps()
            .PrepareRetrieve("fixture-thread_id/+", "", "fixture-step_id/+", &params)
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .Steps()
            .PrepareRetrieve("fixture-thread_id/+", "fixture-run_id/+", "", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 6]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsSubmitToolOutputsRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.submit_tool_outputs")
            .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsRunsSubmitToolOutputsRequest = serde_json::from_str(
        r#"{"tool_outputs":[{"output":"fixture","tool_call_id":"fixture"}],"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .SubmitToolOutputs("fixture-thread_id/+", "fixture-run_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"tool_outputs":[{"output":"fixture","tool_call_id":"fixture"}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Threads().Runs().PrepareSubmitToolOutputs(
        "fixture-thread_id/+",
        "fixture-run_id/+",
        &params,
    )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"tool_outputs":[{"output":"fixture","tool_call_id":"fixture"}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":false,"tool_outputs":[{"output":"fixture","tool_call_id":"fixture"}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareSubmitToolOutputs("", "fixture-run_id/+", &params)
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareSubmitToolOutputs("fixture-thread_id/+", "", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsRunsUpdateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.update")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsRunsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Runs()
        .Update("fixture-thread_id/+", "fixture-run_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Beta().Threads().Runs().PrepareUpdate(
        "fixture-thread_id/+",
        "fixture-run_id/+",
        &params,
    )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareUpdate("", "fixture-run_id/+", &params)
            .is_err()
    );
    assert!(
        client
            .Beta()
            .Threads()
            .Runs()
            .PrepareUpdate("fixture-thread_id/+", "", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedBetaThreadsUpdateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.update")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenBetaThreadsUpdateRequest = serde_json::from_str(
        r#"{"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Beta()
        .Threads()
        .Update("fixture-thread_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Beta()
        .Threads()
        .PrepareUpdate("fixture-thread_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture-thread_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"metadata":{"fixture":"value"},"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Beta().Threads().PrepareUpdate("", &params).is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedContainersCreateRoute() -> TestResult {
    let params: GenContainersCreateRequest = serde_json::from_str(
        r#"{"name":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"file_ids":["fixture"],"memory_limit":"1g","network_policy":{"fixture":true},"skills":[{"fixture":true}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","status":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"last_active_at":1,"memory_limit":"1g","network_policy":{"type":"allowlist","allowed_domains":["fixture"]}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Containers().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","status":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"last_active_at":1,"memory_limit":"1g","network_policy":{"type":"allowlist","allowed_domains":["fixture"]}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"file_ids":["fixture"],"memory_limit":"1g","network_policy":{"fixture":true},"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Containers().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"file_ids":["fixture"],"memory_limit":"1g","network_policy":{"fixture":true},"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/containers",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"file_ids":["fixture"],"memory_limit":"1g","network_policy":{"fixture":true},"skills":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedContainersDeleteRoute() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client.Containers().Delete("fixture-container_id/+").await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/fixture-container_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Containers()
        .PrepareDelete("fixture-container_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/fixture-container_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/fixture-container_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedContainersFilesDeleteRoute() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Containers()
        .Files()
        .Delete("fixture-container_id/+", "fixture-file_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/fixture-container_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Containers()
        .Files()
        .PrepareDelete("fixture-container_id/+", "fixture-file_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/fixture-container_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/containers/fixture-container_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedContainersFilesListRoute() -> TestResult {
    let params: GenContainersFilesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","bytes":1,"container_id":"fixture","created_at":1,"object":"container.file","path":"fixture","source":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Containers()
        .Files()
        .List("fixture-container_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","bytes":1,"container_id":"fixture","created_at":1,"object":"container.file","path":"fixture","source":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B/files",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Containers()
        .Files()
        .PrepareList("fixture-container_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B/files",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B/files",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedContainersFilesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","bytes":1,"container_id":"fixture","created_at":1,"object":"container.file","path":"fixture","source":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Containers()
        .Files()
        .Retrieve("fixture-container_id/+", "fixture-file_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","bytes":1,"container_id":"fixture","created_at":1,"object":"container.file","path":"fixture","source":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Containers()
        .Files()
        .PrepareRetrieve("fixture-container_id/+", "fixture-file_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedContainersListRoute() -> TestResult {
    let params: GenContainersListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"name":"fixture","order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","status":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"last_active_at":1,"memory_limit":"1g","network_policy":{"type":"allowlist","allowed_domains":["fixture"]}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Containers().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","status":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"last_active_at":1,"memory_limit":"1g","network_policy":{"type":"allowlist","allowed_domains":["fixture"]}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["name","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Containers().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["name","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["name","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedContainersRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","status":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"last_active_at":1,"memory_limit":"1g","network_policy":{"type":"allowlist","allowed_domains":["fixture"]}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Containers()
        .Retrieve("fixture-container_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"name":"fixture","object":"fixture","status":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"last_active_at":1,"memory_limit":"1g","network_policy":{"type":"allowlist","allowed_domains":["fixture"]}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Containers()
        .PrepareRetrieve("fixture-container_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/fixture-container_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedLiveCreateRoute() -> TestResult {
    let params: GenLiveCreateRequest = serde_json::from_str(
        r#"{"session":{"model":"fixture","audio":{"output":{"fixture":true}},"client":{"data_channel":{"fixture":true}},"delegation":{"fixture":true},"idle_timeout_s":1,"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}],"wake_policy":{"type":"speech","vad_threshold":0.5}},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Live().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","audio":{"output":{"fixture":true}},"client":{"data_channel":{"fixture":true}},"delegation":{"fixture":true},"idle_timeout_s":1,"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}],"wake_policy":{"type":"speech","vad_threshold":0.5}},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Live().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","audio":{"output":{"fixture":true}},"client":{"data_channel":{"fixture":true}},"delegation":{"fixture":true},"idle_timeout_s":1,"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}],"wake_policy":{"type":"speech","vad_threshold":0.5}},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","audio":{"output":{"fixture":true}},"client":{"data_channel":{"fixture":true}},"delegation":{"fixture":true},"idle_timeout_s":1,"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}],"wake_policy":{"type":"speech","vad_threshold":0.5}},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedLiveSessionsAcceptRoute() -> TestResult {
    let params: GenLiveSessionsAcceptRequest = serde_json::from_str(
        r#"{"session":{"model":"fixture","type":"live","audio":{"output":{"fixture":true}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]}}"#,
    )?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Live()
        .Sessions()
        .Accept("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","type":"live","audio":{"output":{"fixture":true}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Live()
        .Sessions()
        .PrepareAccept("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","type":"live","audio":{"output":{"fixture":true}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","type":"live","audio":{"output":{"fixture":true}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedLiveSessionsForkRoute() -> TestResult {
    let params: GenLiveSessionsForkRequest = serde_json::from_str(
        r#"{"transport":{"sdp":"fixture","type":"webrtc"},"session":{"client":{"data_channel":{"fixture":true}},"delegation":{"type":"responses","acknowledgement_delay_ms":1,"responses":{"fixture":true}},"store":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Live()
        .Sessions()
        .Fork("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"session":{"id":"fixture"},"transport":{"sdp":"fixture","type":"webrtc"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/fork",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"transport":{"sdp":"fixture","type":"webrtc"},"session":{"client":{"data_channel":{"fixture":true}},"delegation":{"type":"responses","acknowledgement_delay_ms":1,"responses":{"fixture":true}},"store":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Live()
        .Sessions()
        .PrepareFork("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/fork",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"transport":{"sdp":"fixture","type":"webrtc"},"session":{"client":{"data_channel":{"fixture":true}},"delegation":{"type":"responses","acknowledgement_delay_ms":1,"responses":{"fixture":true}},"store":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/fork",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"transport":{"sdp":"fixture","type":"webrtc"},"session":{"client":{"data_channel":{"fixture":true}},"delegation":{"type":"responses","acknowledgement_delay_ms":1,"responses":{"fixture":true}},"store":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedLiveSessionsHangupRoute() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Live()
        .Sessions()
        .Hangup("fixture-session_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Live()
        .Sessions()
        .PrepareHangup("fixture-session_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedLiveSessionsReferRoute() -> TestResult {
    let params: GenLiveSessionsReferRequest = serde_json::from_str(r#"{"target_uri":"fixture"}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Live()
        .Sessions()
        .Refer("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Live()
        .Sessions()
        .PrepareRefer("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedLiveSessionsRejectRoute() -> TestResult {
    let params: GenLiveSessionsRejectRequest = serde_json::from_str(r#"{"status_code":1}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Live()
        .Sessions()
        .Reject("fixture-session_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Live()
        .Sessions()
        .PrepareReject("fixture-session_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/fixture-session_id%2F%2B/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedRealtimeCallsAcceptRoute() -> TestResult {
    let params: GenRealtimeCallsAcceptRequest = serde_json::from_str(
        r#"{"model":"fixture","type":"realtime","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"fixture":true},"transcription":{"fixture":true},"turn_detection":{"fixture":true}},"output":{"format":{"fixture":true},"speed":0.5,"voice":{"fixture":true}}},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":1,"output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"reasoning":{"effort":{"fixture":true}},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"tracing":{"fixture":true},"truncation":{"fixture":true}}"#,
    )?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Realtime()
        .Calls()
        .Accept("fixture-call_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","type":"realtime","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"fixture":true},"transcription":{"fixture":true},"turn_detection":{"fixture":true}},"output":{"format":{"fixture":true},"speed":0.5,"voice":{"fixture":true}}},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":1,"output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"reasoning":{"effort":{"fixture":true}},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"tracing":{"fixture":true},"truncation":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Realtime()
        .Calls()
        .PrepareAccept("fixture-call_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","type":"realtime","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"fixture":true},"transcription":{"fixture":true},"turn_detection":{"fixture":true}},"output":{"format":{"fixture":true},"speed":0.5,"voice":{"fixture":true}}},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":1,"output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"reasoning":{"effort":{"fixture":true}},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"tracing":{"fixture":true},"truncation":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","type":"realtime","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"fixture":true},"transcription":{"fixture":true},"turn_detection":{"fixture":true}},"output":{"format":{"fixture":true},"speed":0.5,"voice":{"fixture":true}}},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":1,"output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"reasoning":{"effort":{"fixture":true}},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"tracing":{"fixture":true},"truncation":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedRealtimeCallsHangupRoute() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Realtime()
        .Calls()
        .Hangup("fixture-call_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Realtime()
        .Calls()
        .PrepareHangup("fixture-call_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/hangup",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedRealtimeCallsReferRoute() -> TestResult {
    let params: GenRealtimeCallsReferRequest = serde_json::from_str(r#"{"target_uri":"fixture"}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Realtime()
        .Calls()
        .Refer("fixture-call_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Realtime()
        .Calls()
        .PrepareRefer("fixture-call_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedRealtimeCallsRejectRoute() -> TestResult {
    let params: GenRealtimeCallsRejectRequest = serde_json::from_str(r#"{"status_code":1}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Realtime()
        .Calls()
        .Reject("fixture-call_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Realtime()
        .Calls()
        .PrepareReject("fixture-call_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/fixture-call_id%2F%2B/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":1}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedRealtimeClientSecretsCreateRoute() -> TestResult {
    let params: GenRealtimeClientSecretsCreateRequest = serde_json::from_str(
        r#"{"expires_after":{"anchor":"created_at","seconds":1},"session":{"fixture":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Realtime().ClientSecrets().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"expires_at":1,"session":{"fixture":true},"value":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":1},"session":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Realtime().ClientSecrets().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":1},"session":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"created_at","seconds":1},"session":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedRealtimeTranslationsClientSecretsCreateRoute() -> TestResult {
    let params: GenRealtimeTranslationsClientSecretsCreateRequest = serde_json::from_str(
        r#"{"session":{"model":"fixture","audio":{"input":{"fixture":true},"output":{"fixture":true}}},"expires_after":{"anchor":"created_at","seconds":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"expires_at":1,"session":{"id":"fixture","audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"model":"fixture","type":"translation"},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"expires_at":1,"session":{"id":"fixture","audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"model":"fixture","type":"translation"},"value":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","audio":{"input":{"fixture":true},"output":{"fixture":true}}},"expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","audio":{"input":{"fixture":true},"output":{"fixture":true}}},"expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"fixture","audio":{"input":{"fixture":true},"output":{"fixture":true}}},"expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSkillsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"skill.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Skills().Delete("fixture-skill_id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"skill.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Skills().PrepareDelete("fixture-skill_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSkillsListRoute() -> TestResult {
    let params: GenSkillsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"default_version":"fixture","description":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Skills().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"default_version":"fixture","description":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Skills().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSkillsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"default_version":"fixture","description":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Skills().Retrieve("fixture-skill_id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"default_version":"fixture","description":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Skills().PrepareRetrieve("fixture-skill_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSkillsUpdateRoute() -> TestResult {
    let params: GenSkillsUpdateRequest = serde_json::from_str(r#"{"default_version":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"default_version":"fixture","description":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Skills()
        .Update("fixture-skill_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"default_version":"fixture","description":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default_version":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Skills()
        .PrepareUpdate("fixture-skill_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default_version":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/skills/fixture-skill_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"default_version":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSkillsVersionsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"skill.version.deleted","version":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Skills()
        .Versions()
        .Delete("fixture-skill_id/+", "fixture-version/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"skill.version.deleted","version":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/fixture-skill_id%2F%2B/versions/fixture-version%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Skills()
        .Versions()
        .PrepareDelete("fixture-skill_id/+", "fixture-version/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/fixture-skill_id%2F%2B/versions/fixture-version%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/skills/fixture-skill_id%2F%2B/versions/fixture-version%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSkillsVersionsListRoute() -> TestResult {
    let params: GenSkillsVersionsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"description":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Skills()
        .Versions()
        .List("fixture-skill_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"description":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B/versions",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Skills()
        .Versions()
        .PrepareList("fixture-skill_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B/versions",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B/versions",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSkillsVersionsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"description":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Skills()
        .Versions()
        .Retrieve("fixture-skill_id/+", "fixture-version/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"description":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B/versions/fixture-version%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Skills()
        .Versions()
        .PrepareRetrieve("fixture-skill_id/+", "fixture-version/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B/versions/fixture-version%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/fixture-skill_id%2F%2B/versions/fixture-version%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVideosDeleteRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.videos.delete").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"video.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Videos().Delete("fixture-video_id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"video.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/videos/fixture-video_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Videos().PrepareDelete("fixture-video_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/videos/fixture-video_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/videos/fixture-video_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Videos().PrepareDelete("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedVideosGetCharacterRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.get_character")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Videos()
        .GetCharacter("fixture-character_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"id":"fixture","created_at":1,"name":"fixture"}"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/characters/fixture-character_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Videos()
        .PrepareGetCharacter("fixture-character_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/characters/fixture-character_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/characters/fixture-character_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Videos().PrepareGetCharacter("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedVideosListRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.videos.list").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenVideosListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","completed_at":1,"created_at":1,"error":{"code":"fixture","message":"fixture","headers":{"fixture":"fixture"},"misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Videos().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","completed_at":1,"created_at":1,"error":{"code":"fixture","message":"fixture","headers":{"fixture":"fixture"},"misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Videos().PrepareList(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedVideosRemixRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.videos.remix").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenVideosRemixRequest = serde_json::from_str(r#"{"prompt":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","completed_at":1,"created_at":1,"error":{"code":"fixture","message":"fixture","headers":{"fixture":"fixture"},"misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Videos().Remix("fixture-video_id/+", &params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","completed_at":1,"created_at":1,"error":{"code":"fixture","message":"fixture","headers":{"fixture":"fixture"},"misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/videos/fixture-video_id%2F%2B/remix",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Videos()
        .PrepareRemix("fixture-video_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/videos/fixture-video_id%2F%2B/remix",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/videos/fixture-video_id%2F%2B/remix",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Videos().PrepareRemix("", &params).is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedVideosRetrieveRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.videos.retrieve").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","completed_at":1,"created_at":1,"error":{"code":"fixture","message":"fixture","headers":{"fixture":"fixture"},"misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Videos().Retrieve("fixture-video_id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","completed_at":1,"created_at":1,"error":{"code":"fixture","message":"fixture","headers":{"fixture":"fixture"},"misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/fixture-video_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Videos().PrepareRetrieve("fixture-video_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/fixture-video_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/fixture-video_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Videos().PrepareRetrieve("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksCreateRoute() -> TestResult {
    let params: GenWebhooksCreateRequest = serde_json::from_str(
        r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Webhooks().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Webhooks().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"webhook_endpoint.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Webhooks()
        .Delete("fixture-webhook_endpoint_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"webhook_endpoint.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Webhooks()
        .PrepareDelete("fixture-webhook_endpoint_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksEventTypesListRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":["fixture"],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Webhooks().EventTypes().List().await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Webhooks().EventTypes().PrepareList()?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksListRoute() -> TestResult {
    let params: GenWebhooksListRequest = serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","url":"fixture","updated_at":1}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Webhooks().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","url":"fixture","updated_at":1}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Webhooks().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Webhooks()
        .Retrieve("fixture-webhook_endpoint_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Webhooks()
        .PrepareRetrieve("fixture-webhook_endpoint_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksRotateSecretRoute() -> TestResult {
    let params: GenWebhooksRotateSecretRequest =
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Webhooks()
        .RotateSecret("fixture-webhook_endpoint_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Webhooks()
        .PrepareRotateSecret("fixture-webhook_endpoint_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksTestRoute() -> TestResult {
    let params: GenWebhooksTestRequest =
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Webhooks()
        .Test("fixture-webhook_endpoint_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Webhooks()
        .PrepareTest("fixture-webhook_endpoint_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedWebhooksUpdateRoute() -> TestResult {
    let params: GenWebhooksUpdateRequest = serde_json::from_str(
        r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Webhooks()
        .Update("fixture-webhook_endpoint_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"event_types":["fixture"],"name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","url":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Webhooks()
        .PrepareUpdate("fixture-webhook_endpoint_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/fixture-webhook_endpoint_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"fixture","url":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}
