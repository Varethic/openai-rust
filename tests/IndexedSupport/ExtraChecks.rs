use super::*;
use openai::{Client, Config, Error};
use serde_json::json;

#[tokio::test]
async fn DirectAgentSessionAndAssistantStreamHeaders() -> TestResult {
    let params: GenBetaAgentsSessionsCreateRequest =
        serde_json::from_value(json!({"agent_id":"fixture"}))?;
    let mock = Mock::Sse("data: {\"type\":\"session.created\"}\n\ndata: [DONE]\n\n")?;
    let client = mock.Client()?;
    let mut events = client
        .Beta()
        .Agents()
        .Sessions()
        .CreateStream(&params)
        .await?;
    assert_eq!(
        events.NextJson::<Value>().await?.ok_or("Missing event")?["type"],
        "session.created"
    );
    assert!(events.NextJson::<Value>().await?.is_none());
    assert!(events.IsClosed());
    CheckEventWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions",
        vec![],
        json!({"agent_id":"fixture","stream":true}),
        Some("agents=v1".into()),
    )?;
    let params: GenBetaThreadsCreateAndRunRequest =
        serde_json::from_value(json!({"assistant_id":"fixture"}))?;
    let mock = Mock::Sse("data: {\"type\":\"thread.run.created\"}\n\ndata: [DONE]\n\n")?;
    let mut events = mock
        .Client()?
        .Beta()
        .Threads()
        .CreateAndRunStream(&params)
        .await?;
    assert!(events.NextJson::<Value>().await?.is_some());
    events.Close();
    assert!(events.IsClosed());
    CheckEventWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        vec![],
        json!({"assistant_id":"fixture","stream":true}),
        Some("assistants=v2".into()),
    )?;
    let params: GenBetaThreadsRunsCreateRequest =
        serde_json::from_value(json!({"assistant_id":"fixture"}))?;
    let mock = Mock::Sse("data: [DONE]\n\n")?;
    let mut events = mock
        .Client()?
        .Beta()
        .Threads()
        .Runs()
        .CreateStream("fixture/id", &params)
        .await?;
    assert!(events.NextJson::<Value>().await?.is_none());
    assert!(events.IsClosed());
    CheckEventWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/fixture%2Fid/runs",
        vec![],
        json!({"assistant_id":"fixture","stream":true}),
        Some("assistants=v2".into()),
    )?;
    let params: GenBetaThreadsRunsSubmitToolOutputsRequest = serde_json::from_value(
        json!({"tool_outputs":[{"tool_call_id":"fixture","output":"done"}]}),
    )?;
    let mock = Mock::Sse("data: [DONE]\n\n")?;
    // Path arguments follow the actual template order.
    let mut events = mock
        .Client()?
        .Beta()
        .Threads()
        .Runs()
        .SubmitToolOutputsStream("thread", "run", &params)
        .await?;
    assert!(events.NextJson::<Value>().await?.is_none());
    assert!(events.IsClosed());
    CheckEventWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread/runs/run/submit_tool_outputs",
        vec![],
        json!({"tool_outputs":[{"tool_call_id":"fixture","output":"done"}],"stream":true}),
        Some("assistants=v2".into()),
    )?;
    Ok(())
}

#[tokio::test]
async fn EmptyPathDiagnosticIsSourceQualifiedAndBeforeDispatch() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let prepared = client.Beta().Agents().Sessions().PrepareRetrieve("");
    assert!(
        matches!(prepared,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    let result = client.Beta().Agents().Sessions().Retrieve("").await;
    assert!(
        matches!(result,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
