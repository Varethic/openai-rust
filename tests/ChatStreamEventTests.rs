#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::{
    Chat::{ChatCompletionCreateRequest, ChatTool, KnownChatTool},
    ChatStreamEvents::{ChatStreamEvent, LogprobKind},
    Models::Optional,
    RequestOptions,
    Structured::{OpenAIJsonSchema, SchemaLimits},
    StructuredChat::StrictChatFunction,
};
use serde::Deserialize;
use serde_json::{Value, json};

fn Chunk(choices: Value) -> Value {
    json!({"id":"test","created":0,"model":"test","object":"chat.completion.chunk","choices":choices})
}
fn Wire(choices: &[Value], done: bool) -> String {
    let mut result = choices
        .iter()
        .map(|c| format!("data: {}\n\n", Chunk(c.clone())))
        .collect::<String>();
    if done {
        result.push_str("data: [DONE]\n\n");
    }
    result
}
fn Token(token: &str, bytes: Option<&[u8]>, logprob: f64) -> Value {
    let mut result = json!({"token":token,"logprob":logprob,"top_logprobs":[]});
    if let Some(bytes) = bytes {
        result["bytes"] = json!(bytes);
    }
    result
}
fn Request() -> ChatCompletionCreateRequest {
    let mut request = ChatCompletionCreateRequest::New("test", vec![]);
    request.logprobs = Optional::Value(true);
    request
}
fn Kinds<T>(events: &[ChatStreamEvent<T>]) -> Vec<&'static str> {
    events.iter().map(ChatStreamEvent::Kind).collect()
}
#[tokio::test]
async fn PinnedContentLogprobsEventSnapshotsAndFinalChoice() -> TestResult {
    let first = Token("Foo", Some(&[70, 111, 111]), -0.0025094282);
    let second = Token("!", Some(&[33]), -0.26638845);
    let wire = Wire(
        &[
            json!([{"index":0,"delta":{"role":"assistant"}}]),
            json!([{"index":0,"delta":{"content":"Foo"},"logprobs":{"content":[first]}}]),
            json!([{"index":0,"delta":{"content":"!"},"logprobs":{"content":[second]}}]),
            json!([{"index":0,"delta":{},"finish_reason":"stop"}]),
        ],
        true,
    );
    let mock = Mock::Sse(&wire)?;
    let client = mock.Client()?;
    let mut stream = client
        .ChatCompletions()
        .StreamTools(&Request(), SchemaLimits::default(), RequestOptions::New())
        .await?
        .IntoEvents()?;
    let events = stream.NextBatch().await?.ok_or("missing role")?;
    assert_eq!(Kinds(&events), ["chunk"]);
    for (i, expected) in [&first, &second].into_iter().enumerate() {
        let events = stream.NextBatch().await?.ok_or("missing content")?;
        assert_eq!(
            Kinds(&events),
            ["chunk", "content.delta", "logprobs.content.delta"]
        );
        let ChatStreamEvent::LogprobsDelta {
            choiceIndex: 0,
            kind: LogprobKind::Content,
            delta,
            snapshot,
        } = &events[2]
        else {
            return Err("wrong logprobs event".into());
        };
        assert_eq!(serde_json::to_value(delta)?, json!([expected]));
        assert_eq!(
            serde_json::to_value(snapshot)?,
            if i == 0 {
                json!([first])
            } else {
                json!([first, second])
            }
        );
    }
    let events = stream.NextBatch().await?.ok_or("missing terminal")?;
    assert_eq!(
        Kinds(&events),
        ["chunk", "content.done", "logprobs.content.done"]
    );
    let ChatStreamEvent::ContentDone {
        content, parsed, ..
    } = &events[1]
    else {
        return Err("missing content done".into());
    };
    assert_eq!(content, "Foo!");
    assert!(parsed.is_none());
    let ChatStreamEvent::LogprobsDone {
        kind: LogprobKind::Content,
        snapshot,
        ..
    } = &events[2]
    else {
        return Err("missing logprobs done".into());
    };
    assert_eq!(serde_json::to_value(snapshot)?, json!([first, second]));
    assert!(stream.NextBatch().await?.is_none());
    assert!(stream.IsClosed());
    let finalValue = stream.Collect().await?;
    let choice = &finalValue.completion.choices[0];
    assert_eq!(choice.finishReason, "stop");
    assert_eq!(choice.message.role, "assistant");
    assert_eq!(choice.message.content.as_deref(), Some("Foo!"));
    assert!(
        choice.message.refusal.is_none()
            && choice.message.toolCalls.is_none()
            && choice.message.functionCall.is_none()
            && choice.message.annotations.is_none()
            && choice.message.audio.is_none()
    );
    assert_eq!(
        choice.logprobs.as_ref().and_then(|v| v.get("content")),
        Some(&json!([first, second]))
    );
    assert!(finalValue.choices[0].parsed.is_none());
    let record = mock.Finish()?;
    assert_eq!(record.method, "POST");
    assert_eq!(record.target, "/v1/chat/completions");
    assert_eq!(
        serde_json::from_slice::<Value>(&record.body)?["logprobs"],
        true
    );
    Ok(())
}

#[tokio::test]
async fn PinnedDrainAfterFirstChunkKeepsLogprobsWithoutDoneSentinel() -> TestResult {
    let token = Token("x", None, -0.5);
    let delta = json!([{"index":0,"delta":{"content":"x"},"logprobs":{"content":[token]}}]);
    let wire = Wire(
        &[
            json!([{"index":0,"delta":{"role":"assistant"}}]),
            delta.clone(),
            delta,
            json!([{"index":0,"delta":{},"finish_reason":"stop"}]),
        ],
        false,
    );
    let mock = Mock::Sse(&wire)?;
    let client = mock.Client()?;
    let request = Request();
    let mut stream = client
        .ChatCompletions()
        .StreamTools(&request, SchemaLimits::default(), RequestOptions::New())
        .await?
        .AllowCompletedEof()
        .IntoEvents()?;
    assert_eq!(
        Kinds(&stream.NextBatch().await?.ok_or("missing first chunk")?),
        ["chunk"]
    );
    let completion = stream.Collect().await?;
    let choice = &completion.completion.choices[0];
    assert_eq!(choice.finishReason, "stop");
    assert_eq!(choice.message.content.as_deref(), Some("xx"));
    assert_eq!(
        choice.logprobs.as_ref().and_then(|v| v.get("content")),
        Some(&json!([token, token]))
    );
    let record = mock.Finish()?;
    assert_eq!(
        serde_json::from_slice::<Value>(&record.body)?["logprobs"],
        true
    );
    Ok(())
}

#[derive(Deserialize, Debug, PartialEq)]
struct Answer {
    count: u32,
}
impl OpenAIJsonSchema for Answer {
    fn SchemaName() -> &'static str {
        "Answer"
    }
    fn JsonSchema() -> Value {
        json!({"type":"object","properties":{"count":{"type":"integer"}}})
    }
}
#[tokio::test]
async fn ManagedRichContentAndStrictNonstrictToolsEventLifecycle() -> TestResult {
    let mut request = ChatCompletionCreateRequest::New("test", vec![]);
    let strict = StrictChatFunction::<Answer>("strict_tool", None, SchemaLimits::default())?;
    let mut loose = StrictChatFunction::<Answer>("loose_tool", None, SchemaLimits::default())?;
    let ChatTool::Known(KnownChatTool::Function { function: tool }) = &mut loose else {
        return Err("wrong tool type".into());
    };
    tool.strict = Optional::Value(false);
    request.tools = Some(vec![strict, loose]);
    let wire = Wire(
        &[
            json!([{"index":0,"delta":{"role":"assistant","content":"{\"count\":"}}]),
            json!([{"index":0,"delta":{"content":"2}"}}]),
            json!([{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call_0","type":"function","function":{"name":"strict_tool","arguments":"{\"count\":"}}]}}]),
            json!([{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"arguments":"7}"}}]}}]),
            json!([{"index":0,"delta":{"tool_calls":[{"index":1,"id":"call_1","type":"function","function":{"name":"loose_tool","arguments":"unparsed"}}]}}]),
            json!([{"index":0,"delta":{},"finish_reason":"tool_calls"}]),
        ],
        true,
    );
    let mock = Mock::Sse(&wire)?;
    let client = mock.Client()?;
    let mut stream = client
        .ChatCompletions()
        .Stream::<Answer>(&request, SchemaLimits::default(), RequestOptions::New())
        .await?
        .IntoEvents()?;
    let first = stream.NextBatch().await?.ok_or("missing first")?;
    assert_eq!(Kinds(&first), ["chunk", "content.delta"]);
    let ChatStreamEvent::ContentDelta {
        parsed: Some(part), ..
    } = &first[1]
    else {
        return Err("missing prefix".into());
    };
    assert!(!part.complete);
    assert_eq!(part.value, Some(json!({})));
    let second = stream.NextBatch().await?.ok_or("missing second")?;
    let ChatStreamEvent::ContentDelta {
        parsed: Some(part), ..
    } = &second[1]
    else {
        return Err("missing complete prefix".into());
    };
    assert!(part.complete);
    assert_eq!(part.value, Some(json!({"count":2})));
    let third = stream.NextBatch().await?.ok_or("missing tool call")?;
    assert_eq!(
        Kinds(&third),
        [
            "chunk",
            "tool_calls.function.arguments.delta",
            "content.done"
        ]
    );
    let ChatStreamEvent::ContentDone {
        parsed: Some(answer),
        ..
    } = &third[2]
    else {
        return Err("missing parsed content".into());
    };
    assert_eq!(*answer, Answer { count: 2 });
    let fourth = stream.NextBatch().await?.ok_or("missing tool fragment")?;
    let ChatStreamEvent::FunctionArgumentsDelta {
        parsed: Some(part), ..
    } = &fourth[1]
    else {
        return Err("missing parsed argument".into());
    };
    assert!(part.complete);
    assert_eq!(part.value, Some(json!({"count":7})));
    let fifth = stream.NextBatch().await?.ok_or("missing second tool")?;
    assert_eq!(
        Kinds(&fifth),
        [
            "chunk",
            "tool_calls.function.arguments.delta",
            "tool_calls.function.arguments.done"
        ]
    );
    let ChatStreamEvent::FunctionArgumentsDelta {
        name,
        arguments,
        parsed,
        ..
    } = &fifth[1]
    else {
        return Err("missing loose delta".into());
    };
    assert_eq!(name, "loose_tool");
    assert_eq!(arguments, "unparsed");
    assert!(parsed.is_none());
    let ChatStreamEvent::FunctionArgumentsDone {
        toolIndex: 0,
        parsed: Some(value),
        ..
    } = &fifth[2]
    else {
        return Err("missing strict done".into());
    };
    assert_eq!(*value, json!({"count":7}));
    let last = stream.NextBatch().await?.ok_or("missing terminal")?;
    assert_eq!(
        Kinds(&last),
        ["chunk", "tool_calls.function.arguments.done"]
    );
    let ChatStreamEvent::FunctionArgumentsDone {
        toolIndex: 1,
        parsed,
        ..
    } = &last[1]
    else {
        return Err("missing loose done".into());
    };
    assert!(parsed.is_none());
    assert!(stream.NextBatch().await?.is_none());
    assert!(stream.IsClosed());
    let finalValue = stream.Collect().await?;
    assert_eq!(finalValue.choices[0].parsed, Some(Answer { count: 2 }));
    assert_eq!(
        finalValue.choices[0].functionArguments[0].arguments,
        Some(json!({"count":7}))
    );
    assert!(
        finalValue.choices[0].functionArguments[1]
            .arguments
            .is_none()
    );
    let record = mock.Finish()?;
    let body: Value = serde_json::from_slice(&record.body)?;
    assert_eq!(body["tools"][0]["function"]["strict"], true);
    assert_eq!(body["tools"][1]["function"]["strict"], false);
    Ok(())
}

#[tokio::test]
async fn ManagedRefusalLogprobsEventsAndTerminalEofValidation() -> TestResult {
    let first = Token("No", Some(&[78, 111]), -0.1);
    let second = Token(".", Some(&[46]), -0.2);
    let cases = [
        json!([{"index":0,"delta":{"role":"assistant","refusal":"No"},"logprobs":{"refusal":[first]}}]),
        json!([{"index":0,"delta":{"refusal":"."},"logprobs":{"refusal":[second]}}]),
        json!([{"index":0,"delta":{},"finish_reason":"stop"}]),
    ];
    let mock = Mock::Sse(&Wire(&cases, true))?;
    let client = mock.Client()?;
    let mut stream = client
        .ChatCompletions()
        .Stream::<Answer>(&Request(), SchemaLimits::default(), RequestOptions::New())
        .await?
        .IntoEvents()?;
    for _ in 0..2 {
        let batch = stream.NextBatch().await?.ok_or("missing refusal")?;
        assert_eq!(
            Kinds(&batch),
            ["chunk", "refusal.delta", "logprobs.refusal.delta"]
        );
    }
    let last = stream.NextBatch().await?.ok_or("missing refusal done")?;
    assert_eq!(
        Kinds(&last),
        ["chunk", "refusal.done", "logprobs.refusal.done"]
    );
    let ChatStreamEvent::LogprobsDone {
        kind: LogprobKind::Refusal,
        snapshot,
        ..
    } = &last[2]
    else {
        return Err("wrong refusal logprobs".into());
    };
    assert_eq!(serde_json::to_value(snapshot)?, json!([first, second]));
    let finalValue = stream.Collect().await?;
    assert_eq!(
        finalValue.completion.choices[0].message.refusal.as_deref(),
        Some("No.")
    );
    assert!(finalValue.choices[0].parsed.is_none());
    let _record = mock.Finish()?;
    // Opt-in clean EOF may only conclude a completed typed choice, never an incomplete transport.
    let mock = Mock::Sse(&Wire(&cases[..2], false))?;
    let client = mock.Client()?;
    let mut stream = client
        .ChatCompletions()
        .Stream::<Answer>(&Request(), SchemaLimits::default(), RequestOptions::New())
        .await?
        .AllowCompletedEof()
        .IntoEvents()?;
    for _ in 0..2 {
        assert!(stream.NextBatch().await?.is_some());
    }
    assert!(stream.NextBatch().await.is_err());
    assert!(stream.IsClosed());
    let _record = mock.Finish()?;
    Ok(())
}
