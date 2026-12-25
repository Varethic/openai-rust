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
async fn WireLiteralOrdinary04277D13EB377965() -> TestResult {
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
        .Retrieve("automation_id", "invocation_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareRetrieve("automation_id", "invocation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsAutomationsAutomationInvocation>(
        "client.beta.agents.automations.invocations.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.beta.agents.automations.invocations.retrieve",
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
async fn WireLiteralOrdinary0CD381833A95BEF5() -> TestResult {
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
    let params: Extra::GenBetaThreadsRunsCreateRequest = serde_json::from_str(
        r#"{"additional_instructions":"additional_instructions","additional_messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"assistant_id":"assistant_id","include":["step_details.tool_calls[*].file_search.results[*].content"],"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","stream":false,"temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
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
        .Create("thread_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(
            r#"{"additional_instructions":"additional_instructions","additional_messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","stream":false,"temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
        )?,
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
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRun>(
        "client.beta.threads.runs.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(
            r#"{"additional_instructions":"additional_instructions","additional_messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","stream":false,"temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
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
            "client.beta.threads.runs.create",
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
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(
            r#"{"additional_instructions":"additional_instructions","additional_messages":[{"attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"content":"string","metadata":{"foo":"string"},"role":"user"}],"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","stream":false,"temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"last_messages":1,"type":"auto"}}"#,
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
async fn WireLiteralOrdinary148DA7B810D62640() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","condition":{"status_class":"all","threshold":0.5,"type":"error_rate","window_seconds":1,"status_codes":[]},"created_at":1,"enabled":true,"filters":{"models":[],"observability_tags":[],"project_ids":[],"service_tiers":[]},"name":"fixture","notifications":{"email":{"addresses":[],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":true,"next":"fixture"}"#;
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
        .List("x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareList("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedNextPage<Admin::GenAdminOrganizationHealthHealthAlertRule, true>,
    >(
        "client.admin.organization.projects.health.alert_rules.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.projects.health.alert_rules.list",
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
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary1BB3435F23E58479() -> TestResult {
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
    let response = r#"{"id":"fixture","assistant_id":"fixture","created_at":1,"instructions":"fixture","model":"fixture","object":"thread.run","parallel_tool_calls":true,"status":"queued","thread_id":"fixture","tools":[{"type":"code_interpreter"}],"cancelled_at":1,"completed_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"fixture"},"required_action":{"submit_tool_outputs":{"tool_calls":[{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}]},"type":"submit_tool_outputs"},"response_format":"auto","started_at":1,"tool_choice":"none","truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Create("thread_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let validated = ValidateRawRouteResponse::<Extra::GenBetaThreadsRun>(
        "client.beta.threads.runs.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.beta.threads.runs.create",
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
async fn WireLiteralOrdinary261E56CF8A7FD7DE() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsCreateRequest = serde_json::from_str(
        r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-4.1","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"model":"fixture","object":"assistant","tools":[{"type":"code_interpreter"}],"description":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","response_format":"auto","temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-4.1","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Assistants().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAssistant>(
        "client.beta.assistants.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-4.1","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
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
            "client.beta.assistants.create",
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
        "/v1/assistants",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-4.1","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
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
async fn WireLiteralOrdinary3365DE12660EC5F3() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaChatkitThreadsListItemsRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","attachments":[{"id":"fixture","mime_type":"fixture","name":"fixture","type":"image"}],"content":[{"text":"fixture","type":"input_text"}],"created_at":1,"object":"chatkit.thread_item","thread_id":"fixture","type":"chatkit.user_message","inference_options":{"model":"fixture","tool_choice":{"id":"fixture"}}}],"has_more":true,"last_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Chatkit()
        .Threads()
        .ListItems("cthr_123", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Chatkit()
        .Threads()
        .PrepareListItems("cthr_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenDataRootUnion, true>>(
        "client.beta.chatkit.threads.list_items",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.beta.chatkit.threads.list_items",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenDataRootUnion, true> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinary3857897E0420C535() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","capability_directories":["fixture"],"created_at":1,"files":[{"file_id":"fixture","path":"fixture","type":"file_id"}],"network":{"access":"enabled","allowed_domains":[]},"object":"agent.environment.template","packages":{"npm":[],"python":[],"system":[]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"skill_id":"fixture","type":"skill_reference"}],"updated_at":1,"name":"fixture","desktop":{"enabled":true}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .List(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate, false>,
    >(
        "client.beta.agents.environments.templates.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.beta.agents.environments.templates.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinary447EE750F77DC749() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsVaultsCredentialsCreateRequest = serde_json::from_str(
        r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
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
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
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
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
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
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary4D89C6A0932EEE48() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsCreateRequest = serde_json::from_str(
        r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","async":true}],"updated_at":1,"instructions":"fixture","name":"fixture","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Create(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Extra::GenBetaAgent>("client.beta.agents.create", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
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
            "client.beta.agents.create",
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
        "POST",
        "/v1/agents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary5454BF01C9268810() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    let response = r#"{"object":"user.role","role":{"id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","description":"fixture"},"user":{"id":"fixture","added_at":1,"object":"organization.user","api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","projects":{"data":[{}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"id":"fixture","object":"user","banned":true,"banned_at":1,"email":"fixture","enabled":true,"name":"fixture","picture":"fixture"}}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .Create("user_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Users()
        .Roles()
        .PrepareCreate("user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsersRoleCreateResponse>(
        "client.admin.organization.users.roles.create",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.users.roles.create",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsersRoleCreateResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinary643AA1A53D3D76E9() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsSessionsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","agent":{"id":"fixture","model":"fixture","multi_agent":{"enabled":true},"reasoning":{},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[],"instructions":"fixture","name":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"type":"none"},"last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"request":{"arguments":{"fixture":true},"message":"fixture","server_label":"fixture","type":"mcp_tool_call"},"request_id":"fixture","turn_id":"fixture","type":"mcp_approval_request"}],"spend_control":{"consumed":1,"limit":1},"status":"idle","vault_ids":["fixture"],"error":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Sessions().List(&params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().Sessions().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedPage<Extra::GenBetaAgentSession, false>>(
        "client.beta.agents.sessions.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.beta.agents.sessions.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Extra::GenBetaAgentSession, false> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinary69B7CA94EA3D56E4() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.list")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsListRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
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
async fn WireLiteralOrdinary74A709B7433E4142() -> TestResult {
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
    let response = r#"{"id":"fixture","created_at":1,"data_source":{"source":{"content":[{"item":{}}],"type":"file_content"},"type":"jsonl"},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture","metadata":{"fixture":"fixture"}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Retrieve("eval_id", "run_id").await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let validated = ValidateRawRouteResponse::<Indexed::GenEvalsRunRetrieveResponse>(
        "client.evals.runs.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.evals.runs.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Indexed::GenEvalsRunRetrieveResponse = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinary7CFCA8BB1F2436F0() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest =
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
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
        .Update("x", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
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
        serde_json::from_str(
            r#"{"attribute_transformations":[{"attribute":"x","expression":"x"}],"audience":"x","description":"description","enabled":true,"issuer":"x","name":"x","verification":{"discovery_url":"discovery_url","type":"discovery"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary8A0D47C496F2C0B0() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationWebhooksTestRequest =
        serde_json::from_str(r#"{"event_type":"safety.warning_issued"}"#)?;
    let response = r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .Test("whe_123", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareTest("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        Admin::GenAdminOrganizationOrganizationWebhookTestResult,
    >("client.admin.organization.webhooks.test", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.webhooks.test",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookTestResult =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinary961E6336A8E0B2FE() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"id":"fixture","created_at":1,"created_by":{"type":"developer"},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"environment":{"type":"none"},"input":[{"content":[],"role":"user","type":"message"}],"metadata":{"fixture":"fixture"},"type":"new_session","vault_ids":["fixture"],"agent":{"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{},"type":"function"}],"instructions":"fixture","compaction":{"async":true},"experimental":{"time_awareness":true}},"agent_id":"fixture"},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Resume("automation_id")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareResume("automation_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenAutomationRootUnion>(
        "client.beta.agents.automations.resume",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.beta.agents.automations.resume",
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
        "/v1/agents/automations/automation_id/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinary9FEBFF30F4A46E66() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationGroupsRolesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","metadata":{"fixture":{"fixture":true}},"updated_at":1}],"has_more":true,"next":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .List("group_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareList("group_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedNextPage<Admin::GenAdminOrganizationGroupsRoleListResponse, false>,
    >("client.admin.organization.groups.roles.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.groups.roles.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroupsRoleListResponse, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinaryA30017AB3538B4CC() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationAuditLogsListRequest = serde_json::from_str(
        r#"{"actor_emails":["string"],"actor_ids":["string"],"after":"after","before":"before","effective_at":{"gt":0,"gte":0,"lt":0,"lte":0},"event_types":["api_key.created"],"limit":0,"project_ids":["string"],"resource_ids":["string"],"tenant_only":true}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","effective_at":1,"type":"api_key.created","actor":{"api_key":{},"session":{},"type":"session"},"api_key.created":{"id":"fixture","data":{}},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"id":"fixture","changes_requested":{}},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"id":"fixture","certificate":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[]},"certificates.deactivated":{"certificates":[]},"checkpoint.permission.created":{"id":"fixture","data":{}},"checkpoint.permission.deleted":{"id":"fixture"},"external_key.registered":{"id":"fixture","data":{"fixture":true}},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"id":"fixture","data":{}},"external_storage.removed":{"id":"fixture"},"group.created":{"id":"fixture","data":{}},"group.deleted":{"id":"fixture"},"group.updated":{"id":"fixture","changes_requested":{}},"invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"id":"fixture","data":{}},"ip_allowlist.config.activated":{"configs":[]},"ip_allowlist.config.deactivated":{"configs":[]},"ip_allowlist.created":{"id":"fixture","allowed_ips":[],"name":"fixture"},"ip_allowlist.deleted":{"id":"fixture","allowed_ips":[],"name":"fixture"},"ip_allowlist.updated":{"id":"fixture","allowed_ips":[]},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"id":"fixture","changes_requested":{}},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"id":"fixture","data":{}},"project.deleted":{"id":"fixture"},"project.updated":{"id":"fixture","changes_requested":{}},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"id":"fixture","changes_requested":{}},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"id":"fixture","connector_id":"fixture","connector_name":"fixture","enabled":true,"permissions":[],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":[],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"id":"fixture","connector_id":"fixture","connector_name":"fixture","enabled":true,"permissions":[],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"id":"fixture","changes_requested":{}},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"id":"fixture","data":{}},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"id":"fixture","changes_requested":{}},"user.added":{"id":"fixture","data":{}},"user.deleted":{"id":"fixture"},"user.updated":{"id":"fixture","changes_requested":{}},"workload_identity_provider_mapping.created":{"id":"fixture","data":{"fixture":true},"identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"id":"fixture","changes_requested":{"fixture":true},"identity_provider_id":"fixture"},"workload_identity_provider.created":{"id":"fixture","data":{"fixture":true}},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"id":"fixture","changes_requested":{"fixture":true}}}],"has_more":true,"last_id":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .AuditLogs()
        .List(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .AuditLogs()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<Admin::GenAdminOrganizationAuditLogListResponse, true>,
    >("client.admin.organization.audit_logs.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.audit_logs.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<Admin::GenAdminOrganizationAuditLogListResponse, true> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinaryB1D0B43C9E306E8F() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"metadata":{},"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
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
            r#"{"metadata":{},"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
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
            r#"{"metadata":{},"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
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
            r#"{"metadata":{},"name":"x","run_at":1,"target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"type":"once"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryBBC45DBD9182F386() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsAutomationsCreateRequest = serde_json::from_str(
        r#"{"expression":"x","metadata":{},"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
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
            r#"{"expression":"x","metadata":{},"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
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
            r#"{"expression":"x","metadata":{},"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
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
            r#"{"expression":"x","metadata":{},"name":"x","target":{"environment":{"type":"none"},"input":[{"content":[{"text":"text","type":"input_text"}],"role":"user"}],"type":"new_session"},"timezone":"x","type":"periodic"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryC4F81C2EBD11F37F() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesUpdateRequest = serde_json::from_str(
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
        .Update("environment_template_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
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
        .PrepareUpdate("environment_template_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate>(
        "client.beta.agents.environments.templates.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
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
            "client.beta.agents.environments.templates.update",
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
        "/v1/agents/environments/templates/environment_template_id",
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
async fn WireLiteralOrdinaryC76E7E648A89D788() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationProjectsCertificatesDeactivateRequest =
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
        .Deactivate("project_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareDeactivate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedList<Admin::GenAdminOrganizationProjectsCertificateDeactivateResponse>,
    >(
        "client.admin.organization.projects.certificates.deactivate",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.projects.certificates.deactivate",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedList<Admin::GenAdminOrganizationProjectsCertificateDeactivateResponse> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinaryCDA02D3347136842() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageFileSearchCallsRequest =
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
        .FileSearchCalls(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareFileSearchCalls(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageFileSearchCallsResponse>(
            "client.admin.organization.usage.file_search_calls",
            &raw,
            limits,
        )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.usage.file_search_calls",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageFileSearchCallsResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinaryD5BFC37E5862CB49() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: Extra::GenBetaAgentsUpdateRequest = serde_json::from_str(
        r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
    )?;
    let response = r#"{"id":"fixture","created_at":1,"metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","async":true}],"updated_at":1,"instructions":"fixture","name":"fixture","compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Agents().Update("agent_id", &params).await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Agents().PrepareUpdate("agent_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated =
        ValidateRawRouteResponse::<Extra::GenBetaAgent>("client.beta.agents.update", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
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
            "client.beta.agents.update",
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
        "POST",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"async":true,"defer_loading":true,"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryDF2C0D0A9DFB00A8() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.retrieve")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = r#"{"id":"fixture","created_at":1,"model":"fixture","object":"assistant","tools":[{"type":"code_interpreter"}],"description":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","response_format":"auto","temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"top_p":0.5}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().Retrieve("assistant_id").await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let validated = ValidateRawRouteResponse::<Extra::GenBetaAssistant>(
        "client.beta.assistants.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.beta.assistants.retrieve",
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
async fn WireLiteralOrdinaryE635F69AAD12F628() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageDecisionsRequest = serde_json::from_str(
        r#"{"api_key_ids":["string"],"batch":true,"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"models":["string"],"page":"page","project_ids":["string"],"start_time":0,"user_ids":["string"]}"#,
    )?;
    let response = r#"{"data":[{"end_time":1,"object":"bucket","results":[{"input_tokens":1,"num_model_requests":1,"object":"organization.usage.decisions.result","output_tokens":1}],"start_time":1}],"has_more":true,"object":"page","next_page":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .Decisions(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareDecisions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageDecisionsResponse>(
        "client.admin.organization.usage.decisions",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.usage.decisions",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageDecisionsResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralOrdinaryEBB5210E2ED778E3() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationHealthAlertRulesCreateRequest = serde_json::from_str(
        r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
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
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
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
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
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
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralOrdinaryF4B76BB30B412FE3() -> TestResult {
    let config = openai::Config::AdminOnly("fixture")?;
    let params: Admin::GenAdminOrganizationUsageCompletionsRequest =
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
        .Completions(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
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
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareCompletions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<Admin::GenAdminOrganizationUsageCompletionsResponse>(
        "client.admin.organization.usage.completions",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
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
            "client.admin.organization.usage.completions",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: Admin::GenAdminOrganizationUsageCompletionsResponse =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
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
async fn WireLiteralStrict0D311536AF879CCA() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenChatCompletionsMessagesListRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict2CD5239E3FA8A471() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenChatCompletionsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?;
    let response = r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"message":{"role":"assistant","content":"fixture","refusal":"fixture","annotations":[],"audio":{"id":"fixture","data":"fixture","expires_at":1,"transcript":"fixture"},"function_call":{"arguments":"fixture","name":"fixture"},"tool_calls":[]},"logprobs":{"content":[],"refusal":[]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"fixture"},"moderation":{"input":{"model":"fixture","results":[{"categories":{},"category_applied_input_types":{},"category_scores":{},"flagged":true,"model":"fixture","type":"moderation_result"}],"type":"moderation_results"},"output":{"model":"fixture","results":[{"categories":{},"category_applied_input_types":{},"category_scores":{},"flagged":true,"model":"fixture","type":"moderation_result"}],"type":"moderation_results"}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .Update("completion_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareUpdate("completion_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenChatChatCompletion>(
        "client.chat.completions.update",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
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
            "client.chat.completions.update",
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
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict5A4D59AAD35AF631() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let params: StrictStable::GenChatCompletionsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":0,"metadata":{"foo":"string"},"model":"model","order":"asc"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"message":{"role":"assistant"}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"fixture"},"moderation":{"input":{"model":"fixture","results":[],"type":"moderation_results"},"output":{"model":"fixture","results":[],"type":"moderation_results"}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{},"prompt_tokens_details":{}}}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .List(&params)
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["metadata[foo]","string"],["model","model"],["order","asc"]]"#,
        )?,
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
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<
        IndexedPage<StrictStable::GenChatChatCompletion, false>,
    >("client.chat.completions.list", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["metadata[foo]","string"],["model","model"],["order","asc"]]"#,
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
            "client.chat.completions.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedPage<StrictStable::GenChatChatCompletion, false> =
        serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["metadata[foo]","string"],["model","model"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrict8955F0902F19F266() -> TestResult {
    let config = openai::Config::New("fixture")?;
    let response = r#"{"data":[{"id":"fixture","created":1,"object":"model","owned_by":"fixture","shutdown_date":"fixture"}],"object":"fixture"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.StrictStable().Models().List().await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.StrictStable().Models().PrepareList()?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<IndexedList<StrictStable::GenModel>>(
        "client.models.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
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
            "client.models.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let decoded: IndexedList<StrictStable::GenModel> = serde_json::from_slice(&bytes)?;
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn WireLiteralStrictC3E55280E62F921A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.retrieve")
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
        .Retrieve("ft-AF1WoRqd3aJAHsqc9NY7iL8F")
        .await?;
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F",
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
        .PrepareRetrieve("ft-AF1WoRqd3aJAHsqc9NY7iL8F")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<StrictStable::GenFineTuningFineTuningJob>(
        "client.fine_tuning.jobs.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F",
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
            "client.fine_tuning.jobs.retrieve",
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
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F",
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
