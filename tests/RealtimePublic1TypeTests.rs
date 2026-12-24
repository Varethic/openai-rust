// Native source-derived codec and presence assertions.
use openai::RealtimePublic1Types::*;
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
fn PublicRealtimePublic1Shape45BA4A736BF404C4() {
    Check::<GenRealtimeAudioTranscription>(
        r#"{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeF07710923C8FC6E7() {
    Check::<PublicRealtimeConnectClientEventParam>(
        r#"{"session":{"audio":{"fixture":true}},"type":"session.update","event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape7C7355E1E0C1432E() {
    Check::<GenRealtimeConversationCreatedEvent>(
        r#"{"conversation":{"id":"fixture","object":"realtime.conversation"},"event_id":"fixture","type":"conversation.created"}"#,
        &["conversation", "event_id", "type"],
        &[],
        &[],
        &["conversation", "event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape6F0921E10D0D36C1() {
    Check::<PublicRealtimeConversationItem>(
        r#"{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeC8861E846B114AFA() {
    Check::<GenRealtimeConversationItemAdded>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.added","previous_item_id":"fixture"}"#,
        &["event_id", "item", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape532C4E80085A58C9() {
    Check::<GenRealtimeConversationItemCreateEvent>(
        r#"{"item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.create","event_id":"fixture","previous_item_id":"fixture"}"#,
        &["item", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeEE7ABB1F7185F37A() {
    Check::<GenRealtimeConversationItemCreatedEvent>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.created","previous_item_id":"fixture"}"#,
        &["event_id", "item", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeF95E9285E4853230() {
    Check::<GenRealtimeConversationItemDeleteEvent>(
        r#"{"item_id":"fixture","type":"conversation.item.delete","event_id":"fixture"}"#,
        &["item_id", "type"],
        &[],
        &[],
        &["item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeEE25E6EE8F1F68CE() {
    Check::<GenRealtimeConversationItemDeletedEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"conversation.item.deleted"}"#,
        &["event_id", "item_id", "type"],
        &[],
        &[],
        &["event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape2E8AA38947AFE870() {
    Check::<GenRealtimeConversationItemDone>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.done","previous_item_id":"fixture"}"#,
        &["event_id", "item", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape184A04DF09BA8197() {
    Check::<GenRealtimeConversationItemInputAudioTranscriptionCompletedEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","transcript":"fixture","type":"conversation.item.input_audio_transcription.completed","usage":{"input_tokens":1,"output_tokens":1,"total_tokens":1,"type":"tokens","input_token_details":{"fixture":true}},"languages":[{"code":"fixture"}],"logprobs":[{"token":"fixture","bytes":[1],"logprob":0.5}]}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "transcript",
            "type",
            "usage",
        ],
        &[],
        &[],
        &["content_index", "event_id", "item_id", "transcript", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape8250600FCF604141() {
    Check::<GenRealtimeConversationItemInputAudioTranscriptionDeltaEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"conversation.item.input_audio_transcription.delta","content_index":1,"delta":"fixture","logprobs":[{"token":"fixture","bytes":[1],"logprob":0.5}]}"#,
        &["event_id", "item_id", "type"],
        &[],
        &[],
        &["event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape9B6E93AB272FEF00() {
    Check::<GenRealtimeConversationItemInputAudioTranscriptionFailedEvent>(
        r#"{"content_index":1,"error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture"},"event_id":"fixture","item_id":"fixture","type":"conversation.item.input_audio_transcription.failed"}"#,
        &["content_index", "error", "event_id", "item_id", "type"],
        &[],
        &[],
        &["content_index", "error", "event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape6B8C2FBB3C8AEA5F() {
    Check::<GenRealtimeConversationItemInputAudioTranscriptionSegment>(
        r#"{"id":"fixture","content_index":1,"end":0.5,"event_id":"fixture","item_id":"fixture","speaker":"fixture","start":0.5,"text":"fixture","type":"conversation.item.input_audio_transcription.segment"}"#,
        &[
            "id",
            "content_index",
            "end",
            "event_id",
            "item_id",
            "speaker",
            "start",
            "text",
            "type",
        ],
        &[],
        &[],
        &[
            "id",
            "content_index",
            "end",
            "event_id",
            "item_id",
            "speaker",
            "start",
            "text",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic1Shape8096F9C2ABDD8ADA() {
    Check::<GenRealtimeConversationItemRetrieveEvent>(
        r#"{"item_id":"fixture","type":"conversation.item.retrieve","event_id":"fixture"}"#,
        &["item_id", "type"],
        &[],
        &[],
        &["item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape759CCA7D7C4B9776() {
    Check::<GenRealtimeConversationItemTruncateEvent>(
        r#"{"audio_end_ms":1,"content_index":1,"item_id":"fixture","type":"conversation.item.truncate","event_id":"fixture"}"#,
        &["audio_end_ms", "content_index", "item_id", "type"],
        &[],
        &[],
        &["audio_end_ms", "content_index", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape69E974D65595DC4F() {
    Check::<GenRealtimeConversationItemTruncatedEvent>(
        r#"{"audio_end_ms":1,"content_index":1,"event_id":"fixture","item_id":"fixture","type":"conversation.item.truncated"}"#,
        &[
            "audio_end_ms",
            "content_index",
            "event_id",
            "item_id",
            "type",
        ],
        &[],
        &[],
        &[
            "audio_end_ms",
            "content_index",
            "event_id",
            "item_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic1ShapeC165E9BFC46AE095() {
    Check::<GenRealtimeInputAudioBufferAppendEvent>(
        r#"{"audio":"fixture","type":"input_audio_buffer.append","event_id":"fixture"}"#,
        &["audio", "type"],
        &[],
        &[],
        &["audio", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeCEC7CF303CFF62E9() {
    Check::<GenRealtimeInputAudioBufferClearEvent>(
        r#"{"type":"input_audio_buffer.clear","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeA8213AA3820A7D55() {
    Check::<GenRealtimeInputAudioBufferClearedEvent>(
        r#"{"event_id":"fixture","type":"input_audio_buffer.cleared"}"#,
        &["event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeDA067B9865930EB6() {
    Check::<GenRealtimeInputAudioBufferCommitEvent>(
        r#"{"type":"input_audio_buffer.commit","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeFD1A6C14D11A3715() {
    Check::<GenRealtimeInputAudioBufferCommittedEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.committed","previous_item_id":"fixture"}"#,
        &["event_id", "item_id", "type"],
        &[],
        &[],
        &["event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape9D6757DC22A03696() {
    Check::<GenRealtimeInputAudioBufferDtmfEventReceivedEvent>(
        r#"{"event":"fixture","received_at":1,"type":"input_audio_buffer.dtmf_event_received"}"#,
        &["event", "received_at", "type"],
        &[],
        &[],
        &["event", "received_at", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeDD58E70D4F1DAA1E() {
    Check::<GenRealtimeInputAudioBufferSpeechStartedEvent>(
        r#"{"audio_start_ms":1,"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.speech_started"}"#,
        &["audio_start_ms", "event_id", "item_id", "type"],
        &[],
        &[],
        &["audio_start_ms", "event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeDF68EAAAA6C751A2() {
    Check::<GenRealtimeInputAudioBufferSpeechStoppedEvent>(
        r#"{"audio_end_ms":1,"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.speech_stopped"}"#,
        &["audio_end_ms", "event_id", "item_id", "type"],
        &[],
        &[],
        &["audio_end_ms", "event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape07DE6EB3D9067FD2() {
    Check::<GenRealtimeInputAudioBufferTimeoutTriggered>(
        r#"{"audio_end_ms":1,"audio_start_ms":1,"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.timeout_triggered"}"#,
        &[
            "audio_end_ms",
            "audio_start_ms",
            "event_id",
            "item_id",
            "type",
        ],
        &[],
        &[],
        &[
            "audio_end_ms",
            "audio_start_ms",
            "event_id",
            "item_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic1ShapeD07869B75B5DCC3F() {
    Check::<GenRealtimeLogProbProperties>(
        r#"{"token":"fixture","bytes":[1],"logprob":0.5}"#,
        &["token", "bytes", "logprob"],
        &[],
        &[],
        &["token", "bytes", "logprob"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeE2A385920223ED60() {
    Check::<GenRealtimeMcpListToolsCompleted>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"mcp_list_tools.completed"}"#,
        &["event_id", "item_id", "type"],
        &[],
        &[],
        &["event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape35A2383D394AEDEA() {
    Check::<GenRealtimeMcpListToolsFailed>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"mcp_list_tools.failed"}"#,
        &["event_id", "item_id", "type"],
        &[],
        &[],
        &["event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape906CDBFF4E1C5ACF() {
    Check::<GenRealtimeMcpListToolsInProgress>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"mcp_list_tools.in_progress"}"#,
        &["event_id", "item_id", "type"],
        &[],
        &[],
        &["event_id", "item_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeC46F3F0FB7B8D8F2() {
    Check::<PublicRealtimeNoiseReductionType>(r#""near_field""#, &[], &[], &[], &[]);
    Check::<PublicRealtimeNoiseReductionType>(r#""far_field""#, &[], &[], &[], &[]);
}
#[test]
fn PublicRealtimePublic1ShapeB2DD3D6125F5EEAF() {
    Check::<GenRealtimeOutputAudioBufferClearEvent>(
        r#"{"type":"output_audio_buffer.clear","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape4D6A16324034352A() {
    Check::<GenRealtimeRateLimitsUpdatedEvent>(
        r#"{"event_id":"fixture","rate_limits":[{"limit":1,"name":"requests","remaining":1,"reset_seconds":0.5}],"type":"rate_limits.updated"}"#,
        &["event_id", "rate_limits", "type"],
        &[],
        &[],
        &["event_id", "rate_limits", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape911B45064751483D() {
    Check::<GenRealtimeRealtimeAudioConfig>(
        r#"{"input":{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"fixture":true}},"output":{"format":{"fixture":true},"speed":0.5,"voice":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape99AE555E19BEB68C() {
    Check::<GenRealtimeRealtimeAudioConfigInput>(
        r#"{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeB4506FED40E44EF2() {
    Check::<GenRealtimeRealtimeAudioConfigOutput>(
        r#"{"format":{"fixture":true},"speed":0.5,"voice":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape945F0D2D22D62D7E() {
    Check::<PublicRealtimeRealtimeAudioFormats>(
        r#"{"rate":24000,"type":"audio/pcm"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape1DB0C9E1719ECDD9() {
    Check::<PublicRealtimeRealtimeAudioInputTurnDetection>(
        r#"{"type":"server_vad","create_response":true,"idle_timeout_ms":1,"interrupt_response":true,"prefix_padding_ms":1,"silence_duration_ms":1,"threshold":0.5}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeAA0B363895608CE7() {
    Check::<PublicRealtimeRealtimeClientEvent>(
        r#"{"item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.create","event_id":"fixture","previous_item_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape370D2521F4FF3D7A() {
    Check::<GenRealtimeRealtimeConversationItemAssistantMessage>(
        r#"{"content":[{"fixture":true}],"role":"assistant","type":"message","id":"fixture","object":"realtime.item","status":"completed"}"#,
        &["content", "role", "type"],
        &[],
        &[],
        &["role", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeE0C7D67BFF7F0E60() {
    Check::<GenRealtimeRealtimeConversationItemFunctionCall>(
        r#"{"arguments":"fixture","name":"fixture","type":"function_call","id":"fixture","call_id":"fixture","object":"realtime.item","status":"completed"}"#,
        &["arguments", "name", "type"],
        &[],
        &[],
        &["arguments", "name", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape99A26DE8FF31334D() {
    Check::<GenRealtimeRealtimeConversationItemFunctionCallOutput>(
        r#"{"call_id":"fixture","output":"fixture","type":"function_call_output","id":"fixture","object":"realtime.item","status":"completed"}"#,
        &["call_id", "output", "type"],
        &[],
        &[],
        &["call_id", "output", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape30D63F2479932B3C() {
    Check::<GenRealtimeRealtimeConversationItemSystemMessage>(
        r#"{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"}"#,
        &["content", "role", "type"],
        &[],
        &[],
        &["role", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeC22EAE8CFBC8064E() {
    Check::<GenRealtimeRealtimeConversationItemUserMessage>(
        r#"{"content":[{"fixture":true}],"role":"user","type":"message","id":"fixture","object":"realtime.item","status":"completed"}"#,
        &["content", "role", "type"],
        &[],
        &[],
        &["role", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeF865E717D009EAE3() {
    Check::<GenRealtimeRealtimeError>(
        r#"{"message":"fixture","type":"fixture","code":"fixture","event_id":"fixture","param":"fixture"}"#,
        &["message", "type"],
        &[],
        &[],
        &["message", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape6AC7FBF32089255C() {
    Check::<GenRealtimeRealtimeErrorEvent>(
        r#"{"error":{"message":"fixture","type":"fixture","code":"fixture","event_id":"fixture","param":"fixture"},"event_id":"fixture","type":"error"}"#,
        &["error", "event_id", "type"],
        &[],
        &[],
        &["error", "event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeD737652AF64AC2B0() {
    Check::<GenRealtimeRealtimeFunctionTool>(
        r#"{"description":"fixture","name":"fixture","parameters":{"fixture":true},"type":"function"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape63BD57927628F367() {
    Check::<GenRealtimeRealtimeMcpApprovalRequest>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_approval_request"}"#,
        &["id", "arguments", "name", "server_label", "type"],
        &[],
        &[],
        &["id", "arguments", "name", "server_label", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape06306EE14B3EED52() {
    Check::<GenRealtimeRealtimeMcpApprovalResponse>(
        r#"{"id":"fixture","approval_request_id":"fixture","approve":true,"type":"mcp_approval_response","reason":"fixture"}"#,
        &["id", "approval_request_id", "approve", "type"],
        &[],
        &[],
        &["id", "approval_request_id", "approve", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape7CA499986EBDD819() {
    Check::<GenRealtimeRealtimeMcpListTools>(
        r#"{"server_label":"fixture","tools":[{"fixture":true}],"type":"mcp_list_tools","id":"fixture"}"#,
        &["server_label", "tools", "type"],
        &[],
        &[],
        &["server_label", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape2E2A3A41F2F7692B() {
    Check::<GenRealtimeRealtimeMcpProtocolError>(
        r#"{"code":1,"message":"fixture","type":"protocol_error"}"#,
        &["code", "message", "type"],
        &[],
        &[],
        &["code", "message", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape29C94E1A85FB6A34() {
    Check::<GenRealtimeRealtimeMcpToolCall>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_call","approval_request_id":"fixture","error":{"fixture":true},"output":"fixture"}"#,
        &["id", "arguments", "name", "server_label", "type"],
        &[],
        &[],
        &["id", "arguments", "name", "server_label", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape1ADBE71605CFDD05() {
    Check::<GenRealtimeRealtimeMcpToolExecutionError>(
        r#"{"message":"fixture","type":"tool_execution_error"}"#,
        &["message", "type"],
        &[],
        &[],
        &["message", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape7F2110A9AF0A82D1() {
    Check::<GenRealtimeRealtimeMcphttpError>(
        r#"{"code":1,"message":"fixture","type":"http_error"}"#,
        &["code", "message", "type"],
        &[],
        &[],
        &["code", "message", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeF6FC51E21A80EEEC() {
    Check::<GenRealtimeRealtimeReasoning>(r#"{"effort":"minimal"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicRealtimePublic1ShapeB91C0E3F45B40520() {
    Check::<PublicRealtimeRealtimeReasoningEffort>(r#""minimal""#, &[], &[], &[], &[]);
    Check::<PublicRealtimeRealtimeReasoningEffort>(r#""low""#, &[], &[], &[], &[]);
    Check::<PublicRealtimeRealtimeReasoningEffort>(r#""medium""#, &[], &[], &[], &[]);
    Check::<PublicRealtimeRealtimeReasoningEffort>(r#""high""#, &[], &[], &[], &[]);
    Check::<PublicRealtimeRealtimeReasoningEffort>(r#""xhigh""#, &[], &[], &[], &[]);
}
#[test]
fn PublicRealtimePublic1Shape336092C2507E6F2F() {
    Check::<GenRealtimeRealtimeResponse>(
        r#"{"id":"fixture","audio":{"output":{"format":{"fixture":true},"voice":"fixture"}},"conversation_id":"fixture","max_output_tokens":1,"metadata":{"fixture":"value"},"object":"realtime.response","output":[{"fixture":true}],"output_modalities":["text"],"status":"completed","status_details":{"error":{"code":"fixture","message":"fixture","type":"fixture"},"reason":"turn_detected","type":"completed"},"usage":{"input_token_details":{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"audio_tokens":1,"image_tokens":1,"text_tokens":1},"image_tokens":1,"text_tokens":1},"input_tokens":1,"output_token_details":{"audio_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeBF860727AAD90EB9() {
    Check::<GenRealtimeRealtimeResponseCreateAudioOutput>(
        r#"{"output":{"format":{"fixture":true},"voice":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape8153062362201E26() {
    Check::<GenRealtimeRealtimeResponseCreateMcpTool>(
        r#"{"server_label":"fixture","type":"mcp","allowed_callers":["direct"],"allowed_tools":["fixture"],"authorization":"fixture","connector_id":"connector_dropbox","defer_loading":true,"headers":{"fixture":"fixture"},"require_approval":{"always":{"fixture":true},"never":{"fixture":true}},"server_description":"fixture","server_url":"fixture","tunnel_id":"fixture"}"#,
        &["server_label", "type"],
        &[],
        &[],
        &["server_label", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape3F1E2B3D151DEEDB() {
    Check::<GenRealtimeRealtimeResponseCreateParams>(
        r#"{"audio":{"fixture":true},"conversation":"fixture","input":[{"fixture":true}],"instructions":"fixture","max_output_tokens":{"fixture":true},"metadata":{"fixture":"value"},"output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"fixture":true},"reasoning":{"fixture":true},"tool_choice":{"fixture":true},"tools":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeDB08B2C496D4DEE8() {
    Check::<GenRealtimeRealtimeResponseStatus>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"fixture"},"reason":"turn_detected","type":"completed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape34BAD0CED3D393FE() {
    Check::<GenRealtimeRealtimeResponseUsage>(
        r#"{"input_token_details":{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"audio_tokens":1,"image_tokens":1,"text_tokens":1},"image_tokens":1,"text_tokens":1},"input_tokens":1,"output_token_details":{"audio_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape16ABD35FDA142928() {
    Check::<GenRealtimeRealtimeResponseUsageInputTokenDetails>(
        r#"{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"audio_tokens":1,"image_tokens":1,"text_tokens":1},"image_tokens":1,"text_tokens":1}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeD7DF66CEB372B763() {
    Check::<GenRealtimeRealtimeResponseUsageOutputTokenDetails>(
        r#"{"audio_tokens":1,"text_tokens":1}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape4CFF22F207C8A2FE() {
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"conversation":{"id":"fixture","object":"realtime.conversation"},"event_id":"fixture","type":"conversation.created"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.created","previous_item_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"conversation.item.deleted"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","transcript":"fixture","type":"conversation.item.input_audio_transcription.completed","usage":{"input_tokens":1,"output_tokens":1,"total_tokens":1,"type":"tokens","input_token_details":{"fixture":true}},"languages":[{"code":"fixture"}],"logprobs":[{"token":"fixture","bytes":[1],"logprob":0.5}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"conversation.item.input_audio_transcription.delta","content_index":1,"delta":"fixture","logprobs":[{"token":"fixture","bytes":[1],"logprob":0.5}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture"},"event_id":"fixture","item_id":"fixture","type":"conversation.item.input_audio_transcription.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"type":"conversation.item.retrieved"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"audio_end_ms":1,"content_index":1,"event_id":"fixture","item_id":"fixture","type":"conversation.item.truncated"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"error":{"message":"fixture","type":"fixture","code":"fixture","event_id":"fixture","param":"fixture"},"event_id":"fixture","type":"error"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","type":"input_audio_buffer.cleared"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.committed","previous_item_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event":"fixture","received_at":1,"type":"input_audio_buffer.dtmf_event_received"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"audio_start_ms":1,"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.speech_started"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"audio_end_ms":1,"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.speech_stopped"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","rate_limits":[{"limit":1,"name":"requests","remaining":1,"reset_seconds":0.5}],"type":"rate_limits.updated"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_audio.delta"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_audio.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_audio_transcript.delta"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","transcript":"fixture","type":"response.output_audio_transcript.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"audio":"fixture","text":"fixture","transcript":"fixture","type":"text"},"response_id":"fixture","type":"response.content_part.added"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"audio":"fixture","text":"fixture","transcript":"fixture","type":"text"},"response_id":"fixture","type":"response.content_part.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","response":{"id":"fixture","audio":{"output":{"format":{"fixture":true},"voice":"fixture"}},"conversation_id":"fixture","max_output_tokens":1,"metadata":{"fixture":"value"},"object":"realtime.response","output":[{"fixture":true}],"output_modalities":["text"],"status":"completed","status_details":{"error":{"code":"fixture","message":"fixture","type":"fixture"},"reason":"turn_detected","type":"completed"},"usage":{"input_token_details":{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"audio_tokens":1,"image_tokens":1,"text_tokens":1},"image_tokens":1,"text_tokens":1},"input_tokens":1,"output_token_details":{"audio_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1}},"type":"response.created"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","response":{"id":"fixture","audio":{"output":{"format":{"fixture":true},"voice":"fixture"}},"conversation_id":"fixture","max_output_tokens":1,"metadata":{"fixture":"value"},"object":"realtime.response","output":[{"fixture":true}],"output_modalities":["text"],"status":"completed","status_details":{"error":{"code":"fixture","message":"fixture","type":"fixture"},"reason":"turn_detected","type":"completed"},"usage":{"input_token_details":{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"audio_tokens":1,"image_tokens":1,"text_tokens":1},"image_tokens":1,"text_tokens":1},"input_tokens":1,"output_token_details":{"audio_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1}},"type":"response.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"call_id":"fixture","delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.function_call_arguments.delta"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"arguments":"fixture","call_id":"fixture","event_id":"fixture","item_id":"fixture","name":"fixture","output_index":1,"response_id":"fixture","type":"response.function_call_arguments.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"output_index":1,"response_id":"fixture","type":"response.output_item.added"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"output_index":1,"response_id":"fixture","type":"response.output_item.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_text.delta"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","text":"fixture","type":"response.output_text.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","session":{"fixture":true},"type":"session.created"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","session":{"fixture":true},"type":"session.updated"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","response_id":"fixture","type":"output_audio_buffer.started"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","response_id":"fixture","type":"output_audio_buffer.stopped"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","response_id":"fixture","type":"output_audio_buffer.cleared"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.added","previous_item_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item":{"content":[{"fixture":true}],"role":"system","type":"message","id":"fixture","object":"realtime.item","status":"completed"},"type":"conversation.item.done","previous_item_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"audio_end_ms":1,"audio_start_ms":1,"event_id":"fixture","item_id":"fixture","type":"input_audio_buffer.timeout_triggered"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"id":"fixture","content_index":1,"end":0.5,"event_id":"fixture","item_id":"fixture","speaker":"fixture","start":0.5,"text":"fixture","type":"conversation.item.input_audio_transcription.segment"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"mcp_list_tools.in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"mcp_list_tools.completed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"mcp_list_tools.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.mcp_call_arguments.delta","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"arguments":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.mcp_call_arguments.done"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"type":"response.mcp_call.in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"type":"response.mcp_call.completed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicRealtimeRealtimeServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"type":"response.mcp_call.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape52232C269632F993() {
    Check::<GenRealtimeRealtimeSessionCreateRequest>(
        r#"{"type":"realtime","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"fixture":true}},"output":{"format":{"fixture":true},"speed":0.5,"voice":{"fixture":true}}},"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":1,"model":"fixture","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"reasoning":{"effort":"minimal"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"tracing":"auto","truncation":"auto"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape10133EE337E274D7() {
    Check::<GenRealtimeRealtimeSessionCreateResponse>(
        r#"{"id":"fixture","object":"realtime.session","type":"realtime","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"fixture":true}},"output":{"format":{"fixture":true},"speed":0.5,"voice":"fixture"}},"expires_at":1,"include":["item.input_audio_transcription.logprobs"],"instructions":"fixture","max_output_tokens":1,"model":"fixture","output_modalities":["text"],"prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"reasoning":{"effort":"minimal"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"tracing":"auto","truncation":"auto"}"#,
        &["id", "object", "type"],
        &[],
        &[],
        &["id", "object", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeFFE7B12D95070F58() {
    Check::<PublicRealtimeRealtimeToolChoiceConfig>(r#""none""#, &[], &[], &[], &[]);
}
#[test]
fn PublicRealtimePublic1ShapeC2B9B3B86993CE1B() {
    Check::<PublicRealtimeRealtimeToolsConfig>(r#"[{"fixture":true}]"#, &[], &[], &[], &[]);
}
#[test]
fn PublicRealtimePublic1Shape90603E2C41A79337() {
    Check::<PublicRealtimeRealtimeToolsConfigUnion>(
        r#"{"description":"fixture","name":"fixture","parameters":{"fixture":true},"type":"function"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape543E1EEF4A74B759() {
    Check::<PublicRealtimeRealtimeTracingConfig>(r#""auto""#, &[], &[], &[], &[]);
}
#[test]
fn PublicRealtimePublic1Shape50AB3C57BB2E8645() {
    Check::<GenRealtimeRealtimeTranscriptionSessionAudio>(
        r#"{"input":{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1ShapeCB5E9715AC93CA1C() {
    Check::<GenRealtimeRealtimeTranscriptionSessionAudioInput>(
        r#"{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape1072607572C919AA() {
    Check::<PublicRealtimeRealtimeTranscriptionSessionAudioInputTurnDetection>(
        r#"{"type":"server_vad","create_response":true,"idle_timeout_ms":1,"interrupt_response":true,"prefix_padding_ms":1,"silence_duration_ms":1,"threshold":0.5}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape5D3136073353E078() {
    Check::<GenRealtimeRealtimeTranscriptionSessionCreateRequest>(
        r#"{"type":"transcription","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"fixture":true}}},"include":["item.input_audio_transcription.logprobs"]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape6B9BA124498F9885() {
    Check::<GenRealtimeRealtimeTranscriptionSessionCreateResponse>(
        r#"{"id":"fixture","object":"fixture","type":"transcription","audio":{"input":{"format":{"fixture":true},"noise_reduction":{"strength":0.5,"type":{"fixture":true}},"transcription":{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"},"turn_detection":{"prefix_padding_ms":1,"silence_duration_ms":1,"threshold":0.5,"type":"fixture"}}},"expires_at":1,"include":["item.input_audio_transcription.logprobs"]}"#,
        &["id", "object", "type"],
        &[],
        &[],
        &["id", "object", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeB6E6376F368B9174() {
    Check::<GenRealtimeRealtimeTranscriptionSessionTurnDetection>(
        r#"{"prefix_padding_ms":1,"silence_duration_ms":1,"threshold":0.5,"type":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape95B4C72C5831F5EF() {
    Check::<PublicRealtimeRealtimeTranslationClientEvent>(
        r#"{"session":{"audio":{"fixture":true}},"type":"session.update","event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape8DB2D8B665548DF0() {
    Check::<GenRealtimeRealtimeTranslationInputAudioBufferAppendEvent>(
        r#"{"audio":"fixture","type":"session.input_audio_buffer.append","event_id":"fixture"}"#,
        &["audio", "type"],
        &[],
        &[],
        &["audio", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeCC473883BD9E2CB7() {
    Check::<GenRealtimeRealtimeTranslationInputTranscriptDeltaEvent>(
        r#"{"delta":"fixture","event_id":"fixture","type":"session.input_transcript.delta","elapsed_ms":1}"#,
        &["delta", "event_id", "type"],
        &[],
        &[],
        &["delta", "event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape066D69F909F1A773() {
    Check::<GenRealtimeRealtimeTranslationOutputAudioDeltaEvent>(
        r#"{"delta":"fixture","event_id":"fixture","type":"session.output_audio.delta","channels":1,"elapsed_ms":1,"format":"pcm16","sample_rate":1}"#,
        &["delta", "event_id", "type"],
        &[],
        &[],
        &["delta", "event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape197C3CA55AD09448() {
    Check::<GenRealtimeRealtimeTranslationOutputTranscriptDeltaEvent>(
        r#"{"delta":"fixture","event_id":"fixture","type":"session.output_transcript.delta","elapsed_ms":1}"#,
        &["delta", "event_id", "type"],
        &[],
        &[],
        &["delta", "event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeB09F0B7E95F8AFBF() {
    Check::<PublicRealtimeRealtimeTranslationServerEvent>(
        r#"{"error":{"message":"fixture","type":"fixture","code":"fixture","event_id":"fixture","param":"fixture"},"event_id":"fixture","type":"error"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape0ADB82C347D9E024() {
    Check::<GenRealtimeRealtimeTranslationSessionCloseEvent>(
        r#"{"type":"session.close","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeBDF2CD6BCB6A8CBC() {
    Check::<GenRealtimeRealtimeTranslationSessionClosedEvent>(
        r#"{"event_id":"fixture","type":"session.closed"}"#,
        &["event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeCC04D1694B02BE01() {
    Check::<GenRealtimeRealtimeTranslationSessionCreatedEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","audio":{"fixture":true},"expires_at":1,"model":"fixture","type":"translation"},"type":"session.created"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeBC5D0C5D4FE81D31() {
    Check::<GenRealtimeRealtimeTranslationSessionUpdateEvent>(
        r#"{"session":{"audio":{"fixture":true}},"type":"session.update","event_id":"fixture"}"#,
        &["session", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape812D279728D0C13E() {
    Check::<GenRealtimeRealtimeTranslationSessionUpdateRequest>(
        r#"{"audio":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicRealtimePublic1Shape180DB77251414DC0() {
    Check::<GenRealtimeRealtimeTranslationSessionUpdatedEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","audio":{"fixture":true},"expires_at":1,"model":"fixture","type":"translation"},"type":"session.updated"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeA09D1D428A96CB44() {
    Check::<PublicRealtimeRealtimeTruncation>(r#""auto""#, &[], &[], &[], &[]);
}
#[test]
fn PublicRealtimePublic1ShapeC82C6F6867E3D751() {
    Check::<GenRealtimeRealtimeTruncationRetentionRatio>(
        r#"{"retention_ratio":0.5,"type":"retention_ratio","token_limits":{"fixture":true}}"#,
        &["retention_ratio", "type"],
        &[],
        &[],
        &["retention_ratio", "type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape933E941BFC085814() {
    Check::<GenRealtimeResponseAudioDeltaEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_audio.delta"}"#,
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
fn PublicRealtimePublic1Shape196E243A82641C65() {
    Check::<GenRealtimeResponseAudioDoneEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_audio.done"}"#,
        &[
            "content_index",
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
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic1Shape689DF16981EE4537() {
    Check::<GenRealtimeResponseAudioTranscriptDeltaEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","type":"response.output_audio_transcript.delta"}"#,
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
fn PublicRealtimePublic1Shape1C40E196DD795E9A() {
    Check::<GenRealtimeResponseAudioTranscriptDoneEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"response_id":"fixture","transcript":"fixture","type":"response.output_audio_transcript.done"}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "response_id",
            "transcript",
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
            "transcript",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic1Shape315499AF2B764E2C() {
    Check::<GenRealtimeResponseCancelEvent>(
        r#"{"type":"response.cancel","event_id":"fixture","response_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1ShapeDB5CF7C7ADF0A9E3() {
    Check::<GenRealtimeResponseContentPartAddedEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"audio":"fixture","text":"fixture","transcript":"fixture","type":"text"},"response_id":"fixture","type":"response.content_part.added"}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "response_id",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic1Shape75E0F85CDC54D9FF() {
    Check::<GenRealtimeResponseContentPartDoneEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"audio":"fixture","text":"fixture","transcript":"fixture","type":"text"},"response_id":"fixture","type":"response.content_part.done"}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "response_id",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "response_id",
            "type",
        ],
    );
}
#[test]
fn PublicRealtimePublic1Shape7FFA8CA2E4D2563A() {
    Check::<GenRealtimeResponseCreateEvent>(
        r#"{"type":"response.create","event_id":"fixture","response":{"audio":{"fixture":true},"conversation":"fixture","input":[{"fixture":true}],"instructions":"fixture","max_output_tokens":{"fixture":true},"metadata":{"fixture":"value"},"output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"fixture":true},"reasoning":{"fixture":true},"tool_choice":{"fixture":true},"tools":[{"fixture":true}]}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicRealtimePublic1Shape64849B1F9AE658D5() {
    Check::<GenRealtimeResponseCreatedEvent>(
        r#"{"event_id":"fixture","response":{"id":"fixture","audio":{"output":{"format":{"fixture":true},"voice":"fixture"}},"conversation_id":"fixture","max_output_tokens":1,"metadata":{"fixture":"value"},"object":"realtime.response","output":[{"fixture":true}],"output_modalities":["text"],"status":"completed","status_details":{"error":{"code":"fixture","message":"fixture","type":"fixture"},"reason":"turn_detected","type":"completed"},"usage":{"input_token_details":{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"audio_tokens":1,"image_tokens":1,"text_tokens":1},"image_tokens":1,"text_tokens":1},"input_tokens":1,"output_token_details":{"audio_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1}},"type":"response.created"}"#,
        &["event_id", "response", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
