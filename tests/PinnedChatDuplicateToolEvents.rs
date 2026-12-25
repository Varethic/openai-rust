#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::{
    Chat::ChatCompletionCreateRequest,
    ChatStreamEvents::ChatStreamEvent,
    RequestOptions,
    Structured::{OpenAIJsonSchema, SchemaLimits},
    StructuredChat::StrictChatFunction,
};
use serde::Deserialize;
use serde_json::{Value, json};
#[derive(Debug, Deserialize, PartialEq)]
struct ListFilesArgs {
    path: String,
}
impl OpenAIJsonSchema for ListFilesArgs {
    fn SchemaName() -> &'static str {
        "ListFilesArgs"
    }
    fn JsonSchema() -> Value {
        json!({"type":"object","properties":{"path":{"type":"string"}}})
    }
}
fn Chunk(delta: Value, index: u32, finish: Option<&str>) -> Value {
    json!({"id":"chatcmpl-test","object":"chat.completion.chunk","created":0,"model":"gpt-4o-mini","choices":[{"index":index,"delta":delta,"finish_reason":finish}]})
}
fn Chunks(scenario: &str) -> Vec<Value> {
    let mut chunks = Vec::new();
    let choice = if scenario == "new_choice" { 1 } else { 0 };
    let tool = if matches!(scenario, "existing_tool" | "parallel") {
        1
    } else {
        0
    };
    if matches!(scenario, "after_role" | "empty" | "new_choice") {
        chunks.push(Chunk(
            if scenario == "empty" {
                json!({"role":"assistant","tool_calls":[]})
            } else {
                json!({"role":"assistant"})
            },
            0,
            None,
        ));
    }
    let other = json!({"index":0,"id":"call_other","type":"function","function":{"name":"other","arguments":"{}"}});
    if scenario == "existing_tool" {
        chunks.push(Chunk(
            json!({"role":"assistant","tool_calls":[other.clone()]}),
            choice,
            None,
        ));
    }
    let mut first = vec![
        json!({"index":tool,"id":"call_files","type":"function","function":{"name":"list_files"}}),
        json!({"index":tool,"function":{"arguments":"{\"path\""}}),
    ];
    if scenario == "parallel" {
        first.insert(0, other);
    }
    chunks.push(Chunk(
        json!({"role":"assistant","tool_calls":first}),
        choice,
        None,
    ));
    chunks.push(Chunk(json!({"tool_calls":[{"index":tool,"function":{"arguments":": "}},{"index":tool,"function":{"arguments":"\".\"}"}}]}),choice,None));
    chunks.push(Chunk(json!({}), choice, Some("tool_calls")));
    chunks
}
fn Wire(chunks: &[Value], done: bool) -> String {
    let mut body = String::new();
    for c in chunks {
        body.push_str(&format!("data: {c}\n\n"));
    }
    if done {
        body.push_str("data: [DONE]\n\n");
    }
    body
}
fn Request() -> Result<ChatCompletionCreateRequest, openai::Error> {
    let mut r = ChatCompletionCreateRequest::New("gpt-4o-mini", vec![]);
    r.tools = Some(vec![StrictChatFunction::<ListFilesArgs>(
        "list_files",
        None,
        SchemaLimits::default(),
    )?]);
    Ok(r)
}
#[tokio::test]
async fn PinnedAllSixDuplicateToolCallStreamScenarios() -> TestResult {
    for scenario in [
        "initial",
        "after_role",
        "empty",
        "new_choice",
        "existing_tool",
        "parallel",
    ] {
        let chunks = Chunks(scenario);
        let mock = Mock::Sse(&Wire(&chunks, true))?;
        let client = mock.Client()?;
        let request = Request()?;
        let mut stream = client
            .ChatCompletions()
            .StreamTools(&request, SchemaLimits::default(), RequestOptions::New())
            .await?
            .AllowSparseTerminalChoices()
            .IntoEvents()?;
        let mut raw = vec![];
        let mut fragments = vec![];
        let mut completed = 0usize;
        while let Some(events) = stream.NextBatch().await? {
            for event in events {
                match event {
                    ChatStreamEvent::Chunk(c) => raw.push(c.raw),
                    ChatStreamEvent::FunctionArgumentsDelta {
                        name,
                        argumentsDelta,
                        ..
                    } if name == "list_files" => fragments.push(argumentsDelta),
                    ChatStreamEvent::FunctionArgumentsDone {
                        name,
                        arguments,
                        parsed,
                        ..
                    } if name == "list_files" => {
                        completed += 1;
                        assert_eq!(arguments, r#"{"path": "."}"#);
                        assert_eq!(
                            serde_json::from_value::<ListFilesArgs>(
                                parsed.ok_or("missing parsed arguments")?
                            )?,
                            ListFilesArgs { path: ".".into() }
                        );
                    }
                    _ => (),
                }
            }
        }
        assert!(stream.IsClosed());
        assert_eq!(raw, chunks);
        assert_eq!(fragments, ["", r#"{"path""#, ": ", r#""."}"#]);
        assert_eq!(completed, 1);
        let finalValue = stream.CollectAvailable().await?;
        assert_eq!(
            finalValue.unfinishedChoiceIndices,
            if scenario == "new_choice" {
                vec![0]
            } else {
                vec![]
            }
        );
        if scenario == "new_choice" {
            assert_eq!(finalValue.raw["choices"][0]["message"]["role"], "assistant");
            assert!(finalValue.raw["choices"][0].get("finish_reason").is_none());
        }
        let last = finalValue
            .complete
            .completion
            .choices
            .last()
            .ok_or("missing choice")?;
        let calls = last.message.toolCalls.as_ref().ok_or("missing tools")?;
        let expected = if matches!(scenario, "existing_tool" | "parallel") {
            2
        } else {
            1
        };
        assert_eq!(calls.len(), expected);
        let call = calls.last().ok_or("missing final tool")?;
        assert_eq!(call.id, "call_files");
        let function = call.function.as_ref().ok_or("missing function")?;
        assert_eq!(function.name, "list_files");
        assert_eq!(function.arguments, r#"{"path": "."}"#);
        let projection = finalValue
            .complete
            .choices
            .last()
            .ok_or("missing parsed choice")?
            .functionArguments
            .last()
            .ok_or("missing parsed function")?;
        assert_eq!(
            projection.Decode::<ListFilesArgs>()?,
            Some(ListFilesArgs { path: ".".into() })
        );
        if expected == 2 {
            assert_eq!(calls[0].id, "call_other");
            assert_eq!(
                calls[0]
                    .function
                    .as_ref()
                    .ok_or("missing other function")?
                    .arguments,
                "{}"
            );
        }
        let record = mock.Finish()?;
        let body: Value = serde_json::from_slice(&record.body)?;
        assert_eq!(body["model"], "gpt-4o-mini");
        assert_eq!(body["messages"], json!([]));
        assert_eq!(body["tools"][0]["function"]["name"], "list_files");
        assert_eq!(body["tools"][0]["function"]["strict"], true);
    }
    Ok(())
}
#[tokio::test]
async fn SparseCompatibilityNeverAcceptsUnfinishedOutputOrEofOrStrictCollection() -> TestResult {
    let request = Request()?;
    for (content, done, sparse) in [
        (false, true, false),
        (true, true, true),
        (false, false, true),
    ] {
        let mut chunks = Chunks("new_choice");
        if content {
            chunks[0]["choices"][0]["delta"]["content"] = json!("unfinished");
        }
        let mock = Mock::Sse(&Wire(&chunks, done))?;
        let client = mock.Client()?;
        let base = client
            .ChatCompletions()
            .StreamTools(&request, SchemaLimits::default(), RequestOptions::New())
            .await?
            .AllowCompletedEof();
        let mut stream = if sparse {
            base.AllowSparseTerminalChoices()
        } else {
            base
        };
        for _ in &chunks {
            assert!(stream.NextUpdate().await?.is_some());
        }
        assert!(stream.NextUpdate().await.is_err());
        assert!(stream.IsClosed());
        let _ = mock.Finish()?;
    }
    let chunks = Chunks("new_choice");
    let mock = Mock::Sse(&Wire(&chunks, true))?;
    let client = mock.Client()?;
    let mut stream = client
        .ChatCompletions()
        .StreamTools(&request, SchemaLimits::default(), RequestOptions::New())
        .await?
        .AllowSparseTerminalChoices();
    for _ in &chunks {
        assert!(stream.NextUpdate().await?.is_some());
    }
    assert!(stream.NextUpdate().await?.is_none());
    assert!(stream.Collect().await.is_err());
    let _ = mock.Finish()?;
    Ok(())
}
