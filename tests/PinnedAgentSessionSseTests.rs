#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::SpecialResources::AgentSessionEventStreamRequest;
use openai::{Client, Config, Error};
use serde_json::{Value, json};
#[tokio::test]
async fn PinnedAgentSessionEventStreamActualLiteralQueryAndClose() -> TestResult {
    for include in [None, Some(true)] {
        let mock = Mock::Sse("data: {\"type\":\"session.created\"}\n\ndata: [DONE]\n\n")?;
        let client = mock.Client()?;
        let mut stream = client
            .Beta()
            .Agents()
            .Sessions()
            .Events()
            .Stream(
                "session_id",
                &AgentSessionEventStreamRequest {
                    includeObfuscation: include,
                },
            )
            .await?;
        assert!(!stream.IsClosed());
        assert_eq!(
            stream.NextJson::<Value>().await?,
            Some(json!({"type":"session.created"}))
        );
        stream.Close();
        assert!(stream.IsClosed());
        let query = include
            .map(|v| vec![("include_obfuscation".to_owned(), v.to_string())])
            .unwrap_or_default();
        CheckEventWire(
            mock.Finish()?,
            "GET",
            "/v1/agents/sessions/session_id/events",
            query,
            Value::Null,
            Some("agents=v1".into()),
        )?;
    }
    Ok(())
}
#[tokio::test]
async fn PinnedAgentSessionEventStreamEmptySessionPreflight() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Events().Stream("",&AgentSessionEventStreamRequest{includeObfuscation:None}).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
