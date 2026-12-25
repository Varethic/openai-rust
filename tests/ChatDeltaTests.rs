#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::{
    Chat::ChatCompletionCreateRequest,
    Error,
    PartialJson::ParsePartialJson,
    RequestOptions,
    Structured::SchemaLimits,
    StructuredChat::{ChatAccumulator, MergeStreamDelta},
};
use serde_json::{Value, json};

fn Merge(initial: &Value, delta: &Value) -> Result<Value, Error> {
    MergeStreamDelta(initial, delta, SchemaLimits::default())
}
#[test]
fn PinnedDuplicateIndexesInInitialList() -> TestResult {
    for initial in [
        json!({}),
        json!({"tool_calls":null}),
        json!({"tool_calls":[]}),
    ] {
        let first = json!({"tool_calls":[
            {"index":0,"id":"call_abc","type":"function","function":{"name":"list_files"}},
            {"index":0,"function":{"arguments":r#"{"path""#}}
        ]});
        let second = json!({"tool_calls":[{"index":0,"function":{"arguments":r#": "."}"#}}]});
        let original = initial.clone();
        let merged = Merge(&Merge(&initial, &first)?, &second)?;
        assert_eq!(
            merged,
            json!({"tool_calls":[{"index":0,"id":"call_abc","type":"function","function":{"name":"list_files","arguments":r#"{"path": "."}"#}}]})
        );
        assert_eq!(initial, original);
    }
    Ok(())
}
#[test]
fn PinnedAllExistingDeltaSemantics() -> TestResult {
    for (initial, delta, expected) in [
        (
            json!({}),
            json!({"value":[1,"a"]}),
            json!({"value":[1,"a"]}),
        ),
        (
            json!({"value":null}),
            json!({"value":[1,"a"]}),
            json!({"value":[1,"a"]}),
        ),
        (
            json!({"value":[]}),
            json!({"value":[1,"a"]}),
            json!({"value":[1,"a"]}),
        ),
        (
            json!({"value":[1]}),
            json!({"value":[2,"a"]}),
            json!({"value":[1,2,"a"]}),
        ),
        (
            json!({"value":[]}),
            json!({"value":[{"text":"a"}]}),
            json!({"value":[{"text":"a"}]}),
        ),
        (
            json!({}),
            json!({"value":[{"text":"a"}]}),
            json!({"value":[{"text":"a"}]}),
        ),
        (
            json!({"value":[1]}),
            json!({"value":[]}),
            json!({"value":[1]}),
        ),
        (
            json!({"value":[{"text":"a"}]}),
            json!({"value":[{"index":0,"text":"b"}]}),
            json!({"value":[{"index":0,"text":"ab"}]}),
        ),
        (
            json!({"index":1,"type":"text","text":{"value":"a"},"count":2}),
            json!({"index":1,"type":"text","text":{"value":"b"},"count":3}),
            json!({"index":1,"type":"text","text":{"value":"ab"},"count":5}),
        ),
        (
            json!({"function":{"name":"list_","arguments":"{"}}),
            json!({"function":{"name":"files","arguments":"}"}}),
            json!({"function":{"name":"list_files","arguments":"{}"}}),
        ),
    ] {
        assert_eq!(Merge(&initial, &delta)?, expected);
    }
    Ok(())
}
#[test]
fn PinnedInvalidIndexedDeltaExactReasons() {
    let before = json!({"content":[{"index":0,"text":"a"}]});
    for (entry, expected) in [
        (
            json!("invalid"),
            "Unexpected list delta entry is not a dictionary",
        ),
        (
            json!({"function":{"arguments":"invalid"}}),
            "Expected list delta entry to have an `index` key",
        ),
        (
            json!({"index":"0"}),
            "Unexpected, list delta entry `index` value is not an integer",
        ),
    ] {
        assert!(
            matches!(Merge(&before,&json!({"content":[entry]})),Err(Error::StreamProtocol(actual)) if actual==expected)
        );
        assert_eq!(before, json!({"content":[{"index":0,"text":"a"}]}));
    }
    assert!(
        Merge(
            &before,
            &json!({"content":[{"index":999999999,"text":"bad"}]})
        )
        .is_err()
    );
}
fn Chunk(delta: Value, finish: Option<&str>) -> Value {
    json!({"id":"chatcmpl-test","object":"chat.completion.chunk","created":0,"model":"gpt-test",
    "choices":[{"index":0,"delta":delta,"finish_reason":finish,"logprobs":null}]})
}
#[test]
fn PinnedAllThreePaddingCasesRawSnapshotFinal() -> TestResult {
    for (first, last) in [
        (Some("first-padding"), Some("last-padding")),
        (None, Some("last-padding")),
        (Some(""), Some("")),
    ] {
        let mut state = ChatAccumulator::New(SchemaLimits::default())?;
        for (index, padding) in [first, last].into_iter().enumerate() {
            let mut value = Chunk(
                if index == 0 {
                    json!({"role":"assistant","content":"Hello"})
                } else {
                    json!({"content":" world"})
                },
                if index == 1 { Some("stop") } else { None },
            );
            if let Some(padding) = padding {
                value["obfuscation"] = json!(padding);
            }
            let original = value.clone();
            let decoded = state.AcceptRecord(&value)?;
            assert_eq!(decoded.typed.obfuscation.as_deref(), padding);
            assert_eq!(decoded.raw, original);
            assert!(decoded.snapshot.get("obfuscation").is_none());
            assert_eq!(value, original);
            assert!(
                state
                    .Snapshot()
                    .ok_or("Missing snapshot")?
                    .get("obfuscation")
                    .is_none()
            );
        }
        let result = state.Finish()?;
        assert_eq!(
            result.choices[0].message.content.as_deref(),
            Some("Hello world")
        );
        assert!(!serde_json::to_string(&result)?.contains("obfuscation"));
        assert!(serde_json::to_value(result)?.get("obfuscation").is_none());
    }
    Ok(())
}
#[test]
fn PinnedPreviousMessagesAndNestedToolExtraFields() -> TestResult {
    let mut state = ChatAccumulator::New(SchemaLimits::default())?;
    let mut snapshots = Vec::new();
    for delta in [
        json!({"role":"assistant","content":"a"}),
        json!({"content":"b"}),
        json!({"content":"c","future":"extra"}),
    ] {
        state.Accept(&Chunk(delta, None))?;
        snapshots.push(state.Snapshot().ok_or("Missing snapshot")?);
    }
    let text: Vec<_> = snapshots
        .iter()
        .map(|s| {
            s.pointer("/choices/0/message/content")
                .and_then(Value::as_str)
        })
        .collect();
    assert_eq!(text, vec![Some("a"), Some("ab"), Some("abc")]);
    assert!(snapshots[1].pointer("/choices/0/message/parsed").is_none());
    assert_eq!(snapshots[2]["choices"][0]["message"]["future"], "extra");
    for complete in [false, true] {
        let mut state = ChatAccumulator::New(SchemaLimits::default())?;
        let mut tool = json!({"index":0,"type":"function","function":{"name":"read","arguments":"","future":"ok"}});
        if complete {
            tool["id"] = json!("call");
        }
        let mut first = Chunk(json!({"role":"assistant","tool_calls":[tool]}), None);
        first["choices"][0]["extra_choice"] = json!(2);
        state.Accept(&first)?;
        state.Accept(&Chunk(
            json!({"tool_calls":[{"index":0,"function":{"arguments":"{}"}}]}),
            None,
        ))?;
        let snapshot = state.Snapshot().ok_or("Missing snapshot")?;
        assert_eq!(
            snapshot.pointer("/choices/0/message/tool_calls/0/function/arguments"),
            Some(&json!("{}"))
        );
        assert_eq!(
            snapshot.pointer("/choices/0/message/tool_calls/0/function/future"),
            Some(&json!("ok"))
        );
        assert_eq!(snapshot["choices"][0]["extra_choice"], 2);
        assert_eq!(
            snapshot
                .pointer("/choices/0/message/tool_calls/0/id")
                .is_some(),
            complete
        );
    }
    Ok(())
}
#[test]
fn BoundedPartialJsonPreservesCompletePrefixAndRefusesMalformed() -> TestResult {
    for (input, expected, complete) in [
        ("", None, false),
        ("{\"city\":", Some(json!({})), false),
        (r#"{"city":"San"#, Some(json!({})), false),
        (
            r#"{"city":"SF","forecast":[1,2,"bo"#,
            Some(json!({"city":"SF","forecast":[1,2]})),
            false,
        ),
        (
            r#"{"city":"SF","forecast":[1,2]}"#,
            Some(json!({"city":"SF","forecast":[1,2]})),
            true,
        ),
        ("[1,tru", Some(json!([1])), false),
        ("[1,true]", Some(json!([1, true])), true),
        (
            r#"{"unicode":"\uD83D\uDE00"}"#,
            Some(json!({"unicode":"😀"})),
            true,
        ),
    ] {
        let partial = ParsePartialJson(input, SchemaLimits::default())?;
        assert_eq!(partial.value, expected, "{input}");
        assert_eq!(partial.complete, complete, "{input}");
    }
    for text in [
        "{\"a\":1,}",
        "[1,]",
        "[01]",
        "[true,false]garbage",
        r#"{"bad":"\q"}"#,
    ] {
        assert!(
            ParsePartialJson(text, SchemaLimits::default()).is_err(),
            "{text}"
        );
    }
    let limits = SchemaLimits {
        maxDepth: 3,
        ..SchemaLimits::default()
    };
    assert!(ParsePartialJson("[[[[1]]]]", limits).is_err());
    Ok(())
}
#[tokio::test]
async fn PinnedLooseChunksNativeRawStreamPreservesWire() -> TestResult {
    let payload = json!({"id":"chat_test","object":"chat.completion.chunk","created":1,"model":"test-model","extra_chunk":"one",
        "choices":[{"index":0,"extra_choice":2,"delta":{"content":"Hi","extra_delta":true}}]});
    let mut malformed = payload.clone();
    malformed["created"] = json!("2");
    let mut reserved = payload.clone();
    reserved["_fields_set"] = Value::Null;
    let function = json!({"name":"lookup","arguments":"{}","extra_function":1,"_fields_set":null});
    let mut tool = payload.clone();
    tool["choices"] = json!([{"index":0,"delta":{"tool_calls":[{"index":0,"type":"function","function":function}]}}]);
    let expected = [payload, malformed, reserved, tool];
    let wire = expected
        .iter()
        .map(|v| format!("data: {v}\n\n"))
        .collect::<String>();
    let mock = Mock::Sse(&wire)?;
    let client = mock.Client()?;
    let request = ChatCompletionCreateRequest::New("test-model", vec![]);
    let mut stream = client.ChatCompletions().CreateStream(&request).await?;
    for chunk in &expected {
        assert_eq!(stream.NextJson::<Value>().await?.as_ref(), Some(chunk));
    }
    assert!(stream.NextJson::<Value>().await?.is_none());
    assert!(stream.IsClosed());
    let record = mock.Finish()?;
    assert_eq!(record.target, "/v1/chat/completions");
    let body: Value = serde_json::from_slice(&record.body)?;
    assert_eq!(body["messages"], json!([]));
    assert_eq!(body["stream"], true);
    Ok(())
}
#[tokio::test]
async fn StreamToolsRejectInvalidLimitsBeforeDispatch() -> TestResult {
    let mock = Mock::New("{}")?;
    let client = mock.Client()?;
    let req = ChatCompletionCreateRequest::New("fixture", vec![]);
    let response = client
        .ChatCompletions()
        .StreamTools(
            &req,
            SchemaLimits {
                maxDepth: 0,
                ..SchemaLimits::default()
            },
            RequestOptions::default(),
        )
        .await;
    assert!(response.is_err());
    // The underlying mock worker is bounded; no request was made.
    assert!(mock.Finish().is_err());
    Ok(())
}
