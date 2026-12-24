// Native source-derived codec and presence assertions.
use openai::RealtimePublic2Types::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
fn Subset(actual: &Value, expected: &Value) -> bool {
    match expected {
        Value::Object(m) => actual.as_object().is_some_and(|a| {
            m.iter()
                .all(|(k, v)| a.get(k).is_some_and(|item| Subset(item, v)))
        }),
        Value::Array(v) => actual
            .as_array()
            .is_some_and(|a| a.len() == v.len() && a.iter().zip(v).all(|(a, e)| Subset(a, e))),
        _ => actual == expected,
    }
}
fn Check<T: DeserializeOwned + Serialize>(
    sample: &str,
    required: &[&str],
    nullable: &[&str],
    optionalNonNull: &[&str],
    requiredNonNull: &[&str],
) {
    let expected: Value = serde_json::from_str(sample).unwrap();
    let parsed: T = serde_json::from_value(expected.clone())
        .unwrap_or_else(|error| panic!("Model fixture rejected: {error}"));
    let wire = serde_json::to_value(parsed).unwrap();
    assert!(Subset(&wire, &expected));
    for key in required {
        let mut v = expected.clone();
        v.as_object_mut().unwrap().remove(*key);
        assert!(
            serde_json::from_value::<T>(v).is_err(),
            "Missing required: {key}"
        );
    }
    for key in nullable {
        let mut v = expected.clone();
        v[*key] = Value::Null;
        assert!(
            serde_json::from_value::<T>(v).is_ok(),
            "Required nullable: {key}"
        );
    }
    for key in optionalNonNull.iter().chain(requiredNonNull) {
        let mut v = expected.clone();
        v[*key] = Value::Null;
        assert!(
            serde_json::from_value::<T>(v).is_err(),
            "Explicit null not allowed: {key}"
        );
    }
}
#[test]
fn PublicRealtimePublic2Shape328133CE30EBF89F() {
    Check::<GenRealtimeResponseDoneEvent>(
        r#"{"event_id":"fixture","response":{"id":"fixture","audio":{"output":{"format":{"fixture":true},"voice":"fixture"}},"conversation_id":"fixture","max_output_tokens":1,"metadata":{"fixture":"value"},"object":"realtime.response","output":[{"fixture":true}],"output_modalities":["text"],"status":"completed","status_details":{"error":{"code":"fixture","message":"fixture","type":"fixture"},"reason":"turn_detected","type":"completed"},"usage":{"input_token_details":{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"image_tokens":1,"text_tokens":1},"input_tokens":1,"output_token_details":{"audio_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1}},"type":"response.done"}"#,
        &["event_id", "response", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic2Shape4FDFB4CCFE5938DF() {
    Check::<GenRealtimeResponseFunctionCallArgumentsDeltaEvent>(
        r#"{"call_id":"fixture","delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.function_call_arguments.delta"}"#,
        &[
            "call_id",
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
        &[],
        &[],
        &[
            "call_id",
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic2ShapeA80E56A7C2D3081C() {
    Check::<GenRealtimeResponseFunctionCallArgumentsDoneEvent>(
        r#"{"arguments":"fixture","call_id":"fixture","event_id":"fixture","item_id":"fixture","name":"fixture","output_index":1,"response_id":"fixture","type":"response.function_call_arguments.done"}"#,
        &[
            "arguments",
            "call_id",
            "event_id",
            "item_id",
            "name",
            "output_index",
            "response_id",
            "type",
        ],
        &[],
        &[],
        &[
            "arguments",
            "call_id",
            "event_id",
            "item_id",
            "name",
            "output_index",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic2Shape8DE86D7C648A50AC() {
    Check::<GenRealtimeResponseItemReference>(
        r#"{"id":"fixture","type":"item_reference"}"#,
        &["id", "type"],
        &[],
        &[],
        &["id", "type"],
    );
}
#[test]
fn PublicRealtimePublic2ShapeF0197481D227AE40() {
    Check::<GenRealtimeResponseMcpCallArgumentsDelta>(
        r#"{"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.mcp_call_arguments.delta","obfuscation":"fixture"}"#,
        &[
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
        &[],
        &[],
        &[
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic2ShapeCD82B33141EFDF18() {
    Check::<GenRealtimeResponseMcpCallArgumentsDone>(
        r#"{"arguments":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.mcp_call_arguments.done"}"#,
        &[
            "arguments",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
        &[],
        &[],
        &[
            "arguments",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic2Shape4376089D63AD125C() {
    Check::<GenRealtimeResponseMcpCallCompleted>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"type":"response.mcp_call.completed"}"#,
        &["event_id", "item_id", "output_index", "type"],
        &[],
        &[],
        &["event_id", "item_id", "output_index", "type"],
    );
}
#[test]
fn PublicRealtimePublic2Shape0A5B67B05171BD9B() {
    Check::<GenRealtimeResponseMcpCallFailed>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"type":"response.mcp_call.failed"}"#,
        &["event_id", "item_id", "output_index", "type"],
        &[],
        &[],
        &["event_id", "item_id", "output_index", "type"],
    );
}
#[test]
fn PublicRealtimePublic2Shape010F352D6B31CC31() {
    Check::<GenRealtimeResponseMcpCallInProgress>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"type":"response.mcp_call.in_progress"}"#,
        &["event_id", "item_id", "output_index", "type"],
        &[],
        &[],
        &["event_id", "item_id", "output_index", "type"],
    );
}
#[test]
fn PublicRealtimePublic2Shape520764CCD8E1D034() {
    Check::<GenRealtimeResponseOutputItemAddedEvent>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"output_index":1,"response_id":"fixture","type":"response.output_item.added"}"#,
        &["event_id", "item", "output_index", "response_id", "type"],
        &[],
        &[],
        &["event_id", "output_index", "response_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic2Shape08CDD02CCD23AA12() {
    Check::<GenRealtimeResponseOutputItemDoneEvent>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"output_index":1,"response_id":"fixture","type":"response.output_item.done"}"#,
        &["event_id", "item", "output_index", "response_id", "type"],
        &[],
        &[],
        &["event_id", "output_index", "response_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic2Shape91519538F2FC6080() {
    Check::<GenRealtimeResponseTextDeltaEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_text.delta"}"#,
        &[
            "content_index",
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic2ShapeE46C0165A11520EB() {
    Check::<GenRealtimeResponseTextDoneEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","text":"fixture","type":"response.output_text.done"}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "text",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "text",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic2Shape191D67392FBF707A() {
    Check::<GenRealtimeSessionCreatedEvent>(
        r#"{"event_id":"fixture","session":{"type":"realtime","audio":{"fixture":true},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":{"fixture":true},"model":"fixture","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"fixture":true},"reasoning":{"fixture":true},"tool_choice":{"fixture":true},"tools":{"fixture":true},"tracing":{"fixture":true},"truncation":{"fixture":true}},"type":"session.created"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic2Shape154A86C6818C777B() {
    Check::<GenRealtimeSessionUpdateEvent>(
        r#"{"session":{"type":"realtime","audio":{"fixture":true},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":{"fixture":true},"model":"fixture","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"fixture":true},"reasoning":{"fixture":true},"tool_choice":{"fixture":true},"tools":{"fixture":true},"tracing":{"fixture":true},"truncation":{"fixture":true}},"type":"session.update","event_id":"fixture"}"#,
        &["session", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic2ShapeCDC3ED27A08AE48C() {
    Check::<GenRealtimeSessionUpdatedEvent>(
        r#"{"event_id":"fixture","session":{"type":"realtime","audio":{"fixture":true},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":{"fixture":true},"model":"fixture","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"fixture":true},"reasoning":{"fixture":true},"tool_choice":{"fixture":true},"tools":{"fixture":true},"tracing":{"fixture":true},"truncation":{"fixture":true}},"type":"session.updated"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
