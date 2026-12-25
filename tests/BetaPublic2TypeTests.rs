// Native source-derived codec and presence assertions.
use openai::BetaPublic2Types::*;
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
fn PublicBetaPublic2Shape8191B96CB22FA482() {
    Check::<GenBetaBetaNamespaceToolReference>(
        r#"{"name":"fixture","type":"namespace"}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape628EFC4045251264() {
    Check::<GenBetaBetaReplaceToolUpdate>(
        r#"{"replace":[{"fixture":true}]}"#,
        &["replace"],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2Shape3270D1E1A8AD5F81() {
    Check::<PublicBetaBetaReplayTool>(
        r#"{"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2ShapeCA67544F3CBBFDE9() {
    Check::<GenBetaBetaResponseApplyPatchToolCall>(
        r#"{"id":"fixture","call_id":"fixture","operation":{"diff":"fixture","path":"fixture","type":"create_file"},"status":"in_progress","type":"apply_patch_call","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture"}"#,
        &["id", "call_id", "operation", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeDC183271CEF12CEF() {
    Check::<GenBetaBetaResponseApplyPatchToolCallOutput>(
        r#"{"id":"fixture","call_id":"fixture","status":"completed","type":"apply_patch_call_output","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture","output":"fixture"}"#,
        &["id", "call_id", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeE545E93D0CBEA61A() {
    Check::<GenBetaBetaResponseAudioDeltaEvent>(
        r#"{"delta":"fixture","sequence_number":1,"type":"response.audio.delta","agent":{"agent_name":"fixture"}}"#,
        &["delta", "sequence_number", "type"],
        &[],
        &[],
        &["delta", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeBB4B084FABA0BA7A() {
    Check::<GenBetaBetaResponseAudioDoneEvent>(
        r#"{"sequence_number":1,"type":"response.audio.done","agent":{"agent_name":"fixture"}}"#,
        &["sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeA40B846111CFB6AC() {
    Check::<GenBetaBetaResponseAudioTranscriptDeltaEvent>(
        r#"{"delta":"fixture","sequence_number":1,"type":"response.audio.transcript.delta","agent":{"agent_name":"fixture"}}"#,
        &["delta", "sequence_number", "type"],
        &[],
        &[],
        &["delta", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeE35DAA6580D4F99F() {
    Check::<GenBetaBetaResponseAudioTranscriptDoneEvent>(
        r#"{"sequence_number":1,"type":"response.audio.transcript.done","agent":{"agent_name":"fixture"}}"#,
        &["sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape1813C846A45F8C9E() {
    Check::<GenBetaBetaResponseClientVideoReference>(
        r#"{"execution":"client","type":"input_video_reference","video_id":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["execution", "type", "video_id"],
        &[],
        &[],
        &["execution", "type", "video_id"],
    );
}
#[test]
fn PublicBetaPublic2Shape6AB8BDBDD2831476() {
    Check::<GenBetaBetaResponseClockCall>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call","agent":{"agent_name":"fixture"}}"#,
        &["id", "call_id", "type"],
        &[],
        &[],
        &["id", "call_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape8105186F4CA13697() {
    Check::<GenBetaBetaResponseClockCallOutput>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output","agent":{"agent_name":"fixture"}}"#,
        &["id", "call_id", "output", "type"],
        &[],
        &[],
        &["id", "call_id", "output", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeCBB545B9E042333B() {
    Check::<GenBetaBetaResponseClockCallOutputParam>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output"}"#,
        &["id", "call_id", "output", "type"],
        &[],
        &[],
        &["id", "call_id", "output", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape17C85C255D6D882B() {
    Check::<GenBetaBetaResponseClockCallParam>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call"}"#,
        &["id", "call_id", "type"],
        &[],
        &[],
        &["id", "call_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape3F000CF38D270CD4() {
    Check::<GenBetaBetaResponseCodeInterpreterCallCodeDeltaEvent>(
        r#"{"delta":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call_code.delta","agent":{"agent_name":"fixture"}}"#,
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2Shape5F9B8BB02C1762A4() {
    Check::<GenBetaBetaResponseCodeInterpreterCallCodeDoneEvent>(
        r#"{"code":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call_code.done","agent":{"agent_name":"fixture"}}"#,
        &["code", "item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["code", "item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape888758B90AD772E5() {
    Check::<GenBetaBetaResponseCodeInterpreterCallCompletedEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call.completed","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeC94A3C114E49AB12() {
    Check::<GenBetaBetaResponseCodeInterpreterCallInProgressEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call.in_progress","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape3998AFF5D59F0692() {
    Check::<GenBetaBetaResponseCodeInterpreterCallInterpretingEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call.interpreting","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape2942B1CDBD678C54() {
    Check::<GenBetaBetaResponseCodeInterpreterToolCall>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call","agent":{"agent_name":"fixture"}}"#,
        &["id", "container_id", "status", "type"],
        &[],
        &[],
        &["id", "container_id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape4149D57A90192D67() {
    Check::<GenBetaBetaResponseCompactionCompactingEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.compaction.compacting","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeB610F8769EDEDB81() {
    Check::<GenBetaBetaResponseCompactionItem>(
        r#"{"id":"fixture","encrypted_content":"fixture","type":"compaction","agent":{"agent_name":"fixture"},"created_by":"fixture"}"#,
        &["id", "encrypted_content", "type"],
        &[],
        &[],
        &["id", "encrypted_content", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeA167C92367E87AA5() {
    Check::<GenBetaBetaResponseCompactionItemParam>(
        r#"{"encrypted_content":"fixture","type":"compaction","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &["encrypted_content", "type"],
        &[],
        &[],
        &["encrypted_content", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeC8767E860ABA676B() {
    Check::<GenBetaBetaResponseCompletedEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.completed","agent":{"agent_name":"fixture"}}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape22BA1466AC035E58() {
    Check::<GenBetaBetaResponseComputerToolCall>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"button":"left","type":"click","x":1,"y":1,"keys":["fixture"]},"actions":[{"fixture":true}],"agent":{"agent_name":"fixture"}}"#,
        &["id", "call_id", "pending_safety_checks", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "pending_safety_checks", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeFFD3F203F6AE4EA2() {
    Check::<GenBetaBetaResponseComputerToolCallOutputItem>(
        r#"{"id":"fixture","call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"status":"completed","type":"computer_call_output","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"agent":{"agent_name":"fixture"},"created_by":"fixture"}"#,
        &["id", "call_id", "output", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "output", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeA7C2A864CDF177FE() {
    Check::<GenBetaBetaResponseComputerToolCallOutputScreenshot>(
        r#"{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2Shape9D82686D77C6AD33() {
    Check::<GenBetaBetaResponseConfigurationUpdateItem>(
        r#"{"id":"fixture","type":"configuration_update","agent":{"agent_name":"fixture"},"reasoning":{"effort":"none","experimental":{"persistent":{"deadline":"24h"}}},"text":{"format":{"fixture":true}},"tools":{"replace":[{"fixture":true}]}}"#,
        &["id", "type"],
        &[],
        &[],
        &["id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape14E9522D164F186E() {
    Check::<GenBetaBetaResponseConfigurationUpdateItemParam>(
        r#"{"type":"configuration_update","id":"fixture","agent":{"agent_name":"fixture"},"reasoning":{"effort":"none","experimental":{"persistent":{"deadline":"24h"}}},"text":{"format":{"fixture":true}},"tools":{"replace":[{"fixture":true}]}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2Shape86B9FA7C8D9C802C() {
    Check::<GenBetaBetaResponseContainerReference>(
        r#"{"container_id":"fixture","type":"container_reference"}"#,
        &["container_id", "type"],
        &[],
        &[],
        &["container_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeB7E23264A5D87B32() {
    Check::<GenBetaBetaResponseContentPartAddedEvent>(
        r#"{"content_index":1,"item_id":"fixture","output_index":1,"part":{"annotations":[{"fixture":true}],"text":"fixture","type":"output_text","logprobs":[{"fixture":true}]},"sequence_number":1,"type":"response.content_part.added","agent":{"agent_name":"fixture"}}"#,
        &[
            "content_index",
            "item_id",
            "output_index",
            "part",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2Shape676ECF1F97304F0B() {
    Check::<GenBetaBetaResponseContentPartBufferAppendEvent>(
        r#"{"buffer_id":"fixture","data":"fixture","type":"content_part_buffer.append","stream_id":"fixture"}"#,
        &["buffer_id", "data", "type"],
        &[],
        &[],
        &["buffer_id", "data", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape167CE3BBC3E4A692() {
    Check::<GenBetaBetaResponseContentPartBufferAppendedEvent>(
        r#"{"buffer_id":"fixture","expires_at":1,"type":"content_part_buffer.appended","stream_id":"fixture"}"#,
        &["buffer_id", "expires_at", "type"],
        &[],
        &[],
        &["buffer_id", "expires_at", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeD965A8D666A2C400() {
    Check::<GenBetaBetaResponseContentPartBufferAudio>(
        r#"{"format":{"type":"audio/wav"},"type":"input_audio"}"#,
        &["format", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2Shape3D1F7957A40EA825() {
    Check::<GenBetaBetaResponseContentPartBufferCreateEvent>(
        r#"{"buffer_id":"fixture","content":{"format":{"type":"audio/wav"},"type":"input_audio"},"type":"content_part_buffer.create","stream_id":"fixture"}"#,
        &["buffer_id", "content", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape156F99114986EA9A() {
    Check::<GenBetaBetaResponseContentPartBufferCreatedEvent>(
        r#"{"buffer_id":"fixture","content":{"format":{"type":"audio/wav"},"type":"input_audio"},"expires_at":1,"type":"content_part_buffer.created","stream_id":"fixture"}"#,
        &["buffer_id", "content", "expires_at", "type"],
        &[],
        &[],
        &["buffer_id", "expires_at", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeE324ED4D99F3E2C3() {
    Check::<GenBetaBetaResponseContentPartBufferDeleteEvent>(
        r#"{"buffer_id":"fixture","type":"content_part_buffer.delete","stream_id":"fixture"}"#,
        &["buffer_id", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape77ABEA032F7AF148() {
    Check::<GenBetaBetaResponseContentPartBufferDeletedEvent>(
        r#"{"buffer_id":"fixture","type":"content_part_buffer.deleted","stream_id":"fixture"}"#,
        &["buffer_id", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape6D0CD663C8EB5E43() {
    Check::<GenBetaBetaResponseContentPartBufferReference>(
        r#"{"buffer_id":"fixture","type":"content_part_buffer_reference"}"#,
        &["buffer_id", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape25F6BB4A1970042B() {
    Check::<GenBetaBetaResponseContentPartDoneEvent>(
        r#"{"content_index":1,"item_id":"fixture","output_index":1,"part":{"annotations":[{"fixture":true}],"text":"fixture","type":"output_text","logprobs":[{"fixture":true}]},"sequence_number":1,"type":"response.content_part.done","agent":{"agent_name":"fixture"}}"#,
        &[
            "content_index",
            "item_id",
            "output_index",
            "part",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2ShapeCF7C0AD1398A9A62() {
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"content":{"fixture":true},"role":"user","phase":"commentary","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"content":[{"fixture":true}],"role":"user","agent":{"agent_name":"fixture"},"status":"in_progress","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","agent":{"agent_name":"fixture"},"results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"fixture":true},"actions":[{"fixture":true}],"agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"type":"computer_call_output","id":"fixture","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"agent":{"agent_name":"fixture"},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","action":{"fixture":true},"status":"in_progress","type":"web_search_call","agent":{"agent_name":"fixture"},"results":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"output":{"fixture":true},"type":"function_call_output","id":"fixture","agent":{"agent_name":"fixture"},"call_id":"fixture","caller":{"fixture":true},"name":"fixture","namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"author":"fixture","content":[{"fixture":true}],"recipient":"fixture","type":"agent_message","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"action":"spawn_agent","arguments":"fixture","call_id":"fixture","type":"multi_agent_call","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"action":"spawn_agent","call_id":"fixture","output":[{"text":"fixture","type":"output_text","annotations":[{"fixture":true}]}],"type":"multi_agent_call_output","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"arguments":{"fixture":true},"type":"tool_search_call","id":"fixture","agent":{"agent_name":"fixture"},"call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"tools":[{"fixture":true}],"type":"tool_search_output","id":"fixture","agent":{"agent_name":"fixture"},"call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"role":"developer","tools":[{"fixture":true}],"type":"additional_tools","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"type":"configuration_update","id":"fixture","agent":{"agent_name":"fixture"},"reasoning":{"effort":"none","experimental":{"persistent":{"fixture":true}}},"text":{"format":{"fixture":true}},"tools":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","summary":[{"text":"fixture","type":"summary_text"}],"type":"reasoning","agent":{"agent_name":"fixture"},"content":[{"text":"fixture","type":"reasoning_text"}],"encrypted_content":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","deadline":"fixture","reason":"activated","type":"reasoning_deadline"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"encrypted_content":"fixture","type":"compaction","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","result":"fixture","status":"in_progress","type":"image_generation_call","action":"generate","agent":{"agent_name":"fixture"},"background":"transparent","error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","moderation_details":{"categories":["fixture"],"moderation_stage":"input"}},"output_format":"png","quality":"low","revised_prompt":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","action":{"command":["fixture"],"env":{"fixture":"fixture"},"type":"exec","timeout_ms":1,"user":"fixture","working_directory":"fixture"},"call_id":"fixture","status":"in_progress","type":"local_shell_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","output":"fixture","type":"local_shell_call_output","agent":{"agent_name":"fixture"},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","type":"shell_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"environment":{"fixture":true},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":[{"outcome":{"fixture":true},"stderr":"fixture","stdout":"fixture"}],"type":"shell_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"max_output_length":1,"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"call_id":"fixture","operation":{"fixture":true},"status":"in_progress","type":"apply_patch_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"call_id":"fixture","status":"completed","type":"apply_patch_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"output":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","server_label":"fixture","tools":[{"input_schema":{"fixture":true},"name":"fixture","annotations":{"fixture":true},"description":"fixture"}],"type":"mcp_list_tools","agent":{"agent_name":"fixture"},"error":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_approval_request","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"approval_request_id":"fixture","approve":true,"type":"mcp_approval_response","id":"fixture","agent":{"agent_name":"fixture"},"reason":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_call","agent":{"agent_name":"fixture"},"approval_request_id":"fixture","error":{"fixture":true},"output":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"namespace":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"type":"compaction_trigger","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","agent":{"agent_name":"fixture"},"type":"item_reference"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","code":"fixture","fingerprint":"fixture","type":"program","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","result":"fixture","status":"completed","type":"program_output","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":[{"fixture":true}],"type":"custom_tool_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2ShapeA65FF726C88EDDA6() {
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"async":true,"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"file_search","vector_store_ids":["fixture"],"filters":{"fixture":true},"max_num_results":1,"ranking_options":{"hybrid_search":{"embedding_weight":0.5,"text_weight":0.5},"ranker":"auto","score_threshold":0.5}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(r#"{"type":"computer"}"#, &[], &[], &[], &[]);
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"display_height":1,"display_width":1,"environment":"windows","type":"computer_use_preview"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"web_search","external_web_access":true,"filters":{"allowed_domains":["fixture"]},"image_settings":{"caption":true,"max_results":1},"search_content_types":["text"],"search_context_size":"low","user_location":{"city":"fixture","country":"fixture","region":"fixture","timezone":"fixture","type":"approximate"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"server_label":"fixture","type":"mcp","allowed_callers":["direct"],"allowed_tools":{"fixture":true},"authorization":"fixture","connector_id":"connector_dropbox","defer_loading":true,"headers":{"fixture":"fixture"},"require_approval":{"fixture":true},"server_description":"fixture","server_url":"fixture","tunnel_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"container":{"fixture":true},"type":"code_interpreter","allowed_callers":["direct"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(r#"{"type":"clock"}"#, &[], &[], &[], &[]);
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"programmatic_tool_calling"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"image_generation","action":"generate","background":"transparent","complexity":"low","frame_count":1,"frame_duration_ms":1,"input_fidelity":"high","input_image_mask":{"file_id":"fixture","image_url":"fixture"},"model":"fixture","moderation":"auto","output_compression":1,"output_format":"png","partial_images":1,"quality":"low","size":"fixture","svg":{"model":"fixture","reasoning":{"effort":"none"}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"local_shell"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"shell","allowed_callers":["direct"],"environment":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"async":true,"name":"fixture","type":"custom","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","format":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"description":"fixture","name":"fixture","tools":[{"fixture":true}],"type":"namespace"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"tool_search","description":"fixture","execution":"server","parameters":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"web_search_preview","search_content_types":["text"],"search_context_size":"low","user_location":{"type":"approximate","city":"fixture","country":"fixture","region":"fixture","timezone":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseContextToolParam>(
        r#"{"type":"apply_patch","allowed_callers":["direct"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2Shape6875142168CDB577() {
    Check::<GenBetaBetaResponseConversationParam>(
        r#"{"id":"fixture"}"#,
        &["id"],
        &[],
        &[],
        &["id"],
    );
}
#[test]
fn PublicBetaPublic2ShapeF799DC0ACD77FBD7() {
    Check::<GenBetaBetaResponseCreatedEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.created","agent":{"agent_name":"fixture"}}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeABF17CCE9578908C() {
    Check::<GenBetaBetaResponseCurrentTimeReminder>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder","agent":{"agent_name":"fixture"}}"#,
        &["id", "current_time", "type"],
        &[],
        &[],
        &["id", "current_time", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape8DD0EC9940F88FA2() {
    Check::<GenBetaBetaResponseCurrentTimeReminderParam>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder"}"#,
        &["id", "current_time", "type"],
        &[],
        &[],
        &["id", "current_time", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape7C650A2D298A48D3() {
    Check::<GenBetaBetaResponseCustomToolCall>(
        r#"{"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture"}"#,
        &["call_id", "input", "name", "type"],
        &[],
        &[],
        &["call_id", "input", "name", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape633547AC36C0077D() {
    Check::<GenBetaBetaResponseCustomToolCallInputDeltaEvent>(
        r#"{"delta":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.custom_tool_call_input.delta","agent":{"agent_name":"fixture"}}"#,
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2ShapeB779D0E32E362335() {
    Check::<GenBetaBetaResponseCustomToolCallInputDoneEvent>(
        r#"{"input":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.custom_tool_call_input.done","agent":{"agent_name":"fixture"}}"#,
        &[
            "input",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "input",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2Shape7DEAB159865944C8() {
    Check::<GenBetaBetaResponseCustomToolCallItem>(
        r#"{"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress","created_by":"fixture"}"#,
        &["call_id", "input", "name", "type", "id", "status"],
        &[],
        &[],
        &["call_id", "input", "name", "type", "id", "status"],
    );
}
#[test]
fn PublicBetaPublic2ShapeE0F8D3082D7F0CEA() {
    Check::<GenBetaBetaResponseCustomToolCallOutput>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"type":"direct"}}"#,
        &["call_id", "output", "type"],
        &[],
        &[],
        &["call_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeD00D6EF10D3FDE6A() {
    Check::<GenBetaBetaResponseCustomToolCallOutputItem>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"status":"in_progress","created_by":"fixture"}"#,
        &["call_id", "output", "type", "id", "status"],
        &[],
        &[],
        &["call_id", "type", "id", "status"],
    );
}
#[test]
fn PublicBetaPublic2ShapeE5D16B93B7705A45() {
    Check::<GenBetaBetaResponseErrorEvent>(
        r#"{"code":"fixture","message":"fixture","param":"fixture","sequence_number":1,"type":"error","agent":{"agent_name":"fixture"}}"#,
        &["message", "sequence_number", "type"],
        &[],
        &[],
        &["message", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape7626F8FE7C3B2482() {
    Check::<GenBetaBetaResponseFailedEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.failed","agent":{"agent_name":"fixture"}}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape21F24A2A78E759DE() {
    Check::<GenBetaBetaResponseFileSearchCallCompletedEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.file_search_call.completed","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeECE424055D8A4C86() {
    Check::<GenBetaBetaResponseFileSearchCallInProgressEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.file_search_call.in_progress","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape4D0B92182A07B369() {
    Check::<GenBetaBetaResponseFileSearchCallSearchingEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.file_search_call.searching","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape2398F16DC56623DF() {
    Check::<GenBetaBetaResponseFileSearchToolCall>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","agent":{"agent_name":"fixture"},"results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &["id", "queries", "status", "type"],
        &[],
        &[],
        &["id", "queries", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeCB517406B6E0DC91() {
    Check::<PublicBetaBetaResponseFormatTextConfig>(r#"{"type":"text"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic2ShapeFB94A1A4A55183B5() {
    Check::<GenBetaBetaResponseFormatTextJSONSchemaConfig>(
        r#"{"name":"fixture","schema":{"fixture":{"fixture":true}},"type":"json_schema","description":"fixture","strict":true}"#,
        &["name", "schema", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape79CADB79EC209008() {
    Check::<GenBetaBetaResponseFunctionCallArgumentsDeltaEvent>(
        r#"{"delta":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.function_call_arguments.delta","agent":{"agent_name":"fixture"}}"#,
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2ShapeFE5DAF2266E8C364() {
    Check::<GenBetaBetaResponseFunctionCallArgumentsDoneEvent>(
        r#"{"arguments":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.function_call_arguments.done","agent":{"agent_name":"fixture"}}"#,
        &[
            "arguments",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "arguments",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2ShapeD2A5A856FE5881BF() {
    Check::<PublicBetaBetaResponseFunctionCallOutputItem>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2Shape36FFF2863B36684E() {
    Check::<PublicBetaBetaResponseFunctionCallOutputItemList>(
        r#"[{"fixture":true}]"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2ShapeC7B6AD5B4501B0F8() {
    Check::<GenBetaBetaResponseFunctionShellCallOutputContent>(
        r#"{"outcome":{"type":"timeout"},"stderr":"fixture","stdout":"fixture"}"#,
        &["outcome", "stderr", "stdout"],
        &[],
        &[],
        &["stderr", "stdout"],
    );
}
#[test]
fn PublicBetaPublic2Shape7F904970B07FB301() {
    Check::<GenBetaBetaResponseFunctionShellToolCall>(
        r#"{"id":"fixture","action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","environment":{"type":"local"},"status":"in_progress","type":"shell_call","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture"}"#,
        &["id", "action", "call_id", "status", "type"],
        &[],
        &[],
        &["id", "action", "call_id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeCC94F043A29E8583() {
    Check::<GenBetaBetaResponseFunctionShellToolCallOutput>(
        r#"{"id":"fixture","call_id":"fixture","max_output_length":1,"output":[{"outcome":{"fixture":true},"stderr":"fixture","stdout":"fixture","created_by":"fixture"}],"status":"in_progress","type":"shell_call_output","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture"}"#,
        &["id", "call_id", "output", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeF8E89C5E5F7FAD28() {
    Check::<GenBetaBetaResponseFunctionToolCall>(
        r#"{"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress"}"#,
        &["arguments", "call_id", "name", "type"],
        &[],
        &[],
        &["arguments", "call_id", "name", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape9DC9654C72FF9C38() {
    Check::<GenBetaBetaResponseFunctionToolCallItem>(
        r#"{"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress","created_by":"fixture"}"#,
        &["arguments", "call_id", "name", "type", "id", "status"],
        &[],
        &[],
        &["arguments", "call_id", "name", "type", "id", "status"],
    );
}
#[test]
fn PublicBetaPublic2Shape166403D2812A8AB1() {
    Check::<GenBetaBetaResponseFunctionToolCallOutputItem>(
        r#"{"id":"fixture","output":"fixture","status":"in_progress","type":"function_call_output","agent":{"agent_name":"fixture"},"call_id":"fixture","caller":{"type":"direct"},"created_by":"fixture","name":"fixture","namespace":"fixture"}"#,
        &["id", "output", "status", "type"],
        &[],
        &[],
        &["id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape894F49B8E6981161() {
    Check::<GenBetaBetaResponseFunctionWebSearch>(
        r#"{"id":"fixture","action":{"type":"search","queries":["fixture"],"query":"fixture","sources":[{"fixture":true}]},"status":"in_progress","type":"web_search_call","agent":{"agent_name":"fixture"},"results":[{"fixture":true}]}"#,
        &["id", "action", "status", "type"],
        &[],
        &[],
        &["id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeBC8AE43BB13240C2() {
    Check::<GenBetaBetaResponseHostedVideoReference>(
        r#"{"execution":"server","file_id":"fixture","type":"input_video_reference","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["execution", "file_id", "type"],
        &[],
        &[],
        &["execution", "file_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape45C8FF30974A31C7() {
    Check::<GenBetaBetaResponseImageGenCallCompletedEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.image_generation_call.completed","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape2046B3D5623DAE46() {
    Check::<GenBetaBetaResponseImageGenCallGeneratingEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.image_generation_call.generating","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeA9C2A4AF7400ADE3() {
    Check::<GenBetaBetaResponseImageGenCallInProgressEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.image_generation_call.in_progress","agent":{"agent_name":"fixture"}}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape1B6D11C781F0BE14() {
    Check::<GenBetaBetaResponseImageGenCallPartialImageEvent>(
        r#"{"item_id":"fixture","output_index":1,"partial_image_b64":"fixture","partial_image_index":1,"sequence_number":1,"type":"response.image_generation_call.partial_image","agent":{"agent_name":"fixture"},"background":"fixture","output_format":"fixture","quality":"fixture","size":"fixture"}"#,
        &[
            "item_id",
            "output_index",
            "partial_image_b64",
            "partial_image_index",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "item_id",
            "output_index",
            "partial_image_b64",
            "partial_image_index",
            "sequence_number",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic2Shape32D726F51DF17EAE() {
    Check::<GenBetaBetaResponseInProgressEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.in_progress","agent":{"agent_name":"fixture"}}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape45F1752115F0C774() {
    Check::<PublicBetaBetaResponseIncludable>(r#""file_search_call.results""#, &[], &[], &[], &[]);
    Check::<PublicBetaBetaResponseIncludable>(r#""web_search_call.results""#, &[], &[], &[], &[]);
    Check::<PublicBetaBetaResponseIncludable>(
        r#""web_search_call.action.sources""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseIncludable>(
        r#""message.input_image.image_url""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseIncludable>(
        r#""computer_call_output.output.image_url""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseIncludable>(
        r#""code_interpreter_call.outputs""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseIncludable>(
        r#""reasoning.encrypted_content""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseIncludable>(
        r#""message.output_text.logprobs""#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2Shape8581AF0A7C328B3B() {
    Check::<GenBetaBetaResponseIncompleteEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.incomplete","agent":{"agent_name":"fixture"}}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeBD0D675D06F87AC3() {
    Check::<GenBetaBetaResponseInjectCreatedEvent>(
        r#"{"response_id":"fixture","sequence_number":1,"type":"response.inject.created","stream_id":"fixture"}"#,
        &["response_id", "sequence_number", "type"],
        &[],
        &[],
        &["response_id", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape168B829168CC6112() {
    Check::<GenBetaBetaResponseInjectEvent>(
        r#"{"input":[{"fixture":true}],"response_id":"fixture","type":"response.inject"}"#,
        &["input", "response_id", "type"],
        &[],
        &[],
        &["response_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape26ADE1FC71F8ECD4() {
    Check::<GenBetaBetaResponseInjectFailedEvent>(
        r#"{"error":{"code":"response_already_completed","message":"fixture"},"input":[{"fixture":true}],"response_id":"fixture","sequence_number":1,"type":"response.inject.failed","stream_id":"fixture"}"#,
        &["error", "input", "response_id", "sequence_number", "type"],
        &[],
        &[],
        &["error", "response_id", "sequence_number", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape9CD11FCD34022B8A() {
    Check::<PublicBetaBetaResponseInput>(r#"[{"fixture":true}]"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic2ShapeE0E97CDB10D51239() {
    Check::<PublicBetaBetaResponseInputAudioContentParam>(
        r#"{"audio_url":"fixture","type":"input_audio","format":{"fixture":true},"prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2Shape49329933CF47B448() {
    Check::<GenBetaBetaResponseInputAudioFile>(
        r#"{"file_id":"fixture","type":"input_audio","format":{"type":"audio/wav"},"prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["file_id", "type"],
        &[],
        &[],
        &["file_id", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape997EC81BEE43C288() {
    Check::<PublicBetaBetaResponseInputAudioFormat>(r#"{"type":"audio/wav"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic2Shape4175E8CC11AC89FD() {
    Check::<GenBetaBetaResponseInputAudioURL>(
        r#"{"audio_url":"fixture","type":"input_audio","format":{"type":"audio/wav"},"prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["audio_url", "type"],
        &[],
        &[],
        &["audio_url", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape45F8527DC0866FD1() {
    Check::<PublicBetaBetaResponseInputContent>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2ShapeD3567BBB295D141A() {
    Check::<GenBetaBetaResponseInputFile>(
        r#"{"type":"input_file","detail":"auto","file_data":"fixture","file_id":"fixture","file_url":"fixture","filename":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2Shape19E846EEB0485E97() {
    Check::<GenBetaBetaResponseInputFileContent>(
        r#"{"type":"input_file","detail":"auto","file_data":"fixture","file_id":"fixture","file_url":"fixture","filename":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2Shape0F90D4A3DD1152D1() {
    Check::<GenBetaBetaResponseInputImage>(
        r#"{"detail":{"fixture":true},"type":"input_image","file_id":"fixture","image_url":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["detail", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2Shape5CA1866F0E3FDCE5() {
    Check::<GenBetaBetaResponseInputImageContent>(
        r#"{"type":"input_image","detail":{"fixture":true},"file_id":"fixture","image_url":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeE61827B06831CC3F() {
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"content":{"fixture":true},"role":"user","phase":"commentary","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"content":[{"fixture":true}],"role":"user","agent":{"agent_name":"fixture"},"status":"in_progress","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","agent":{"agent_name":"fixture"},"results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"button":"left","type":"click","x":1,"y":1,"keys":["fixture"]},"actions":[{"fixture":true}],"agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"type":"computer_call_output","id":"fixture","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"agent":{"agent_name":"fixture"},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","action":{"type":"search","queries":["fixture"],"query":"fixture","sources":[{"fixture":true}]},"status":"in_progress","type":"web_search_call","agent":{"agent_name":"fixture"},"results":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"output":{"fixture":true},"type":"function_call_output","id":"fixture","agent":{"agent_name":"fixture"},"call_id":"fixture","caller":{"fixture":true},"name":"fixture","namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"author":"fixture","content":[{"fixture":true}],"recipient":"fixture","type":"agent_message","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"action":"spawn_agent","arguments":"fixture","call_id":"fixture","type":"multi_agent_call","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"action":"spawn_agent","call_id":"fixture","output":[{"text":"fixture","type":"output_text","annotations":[{"fixture":true}]}],"type":"multi_agent_call_output","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"arguments":{"fixture":true},"type":"tool_search_call","id":"fixture","agent":{"agent_name":"fixture"},"call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"tools":[{"fixture":true}],"type":"tool_search_output","id":"fixture","agent":{"agent_name":"fixture"},"call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"role":"developer","tools":[{"fixture":true}],"type":"additional_tools","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"type":"configuration_update","id":"fixture","agent":{"agent_name":"fixture"},"reasoning":{"effort":"none","experimental":{"persistent":{"deadline":"24h"}}},"text":{"format":{"fixture":true}},"tools":{"replace":[{"fixture":true}]}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","summary":[{"text":"fixture","type":"summary_text"}],"type":"reasoning","agent":{"agent_name":"fixture"},"content":[{"text":"fixture","type":"reasoning_text"}],"encrypted_content":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","deadline":"fixture","reason":"activated","type":"reasoning_deadline"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"encrypted_content":"fixture","type":"compaction","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","result":"fixture","status":"in_progress","type":"image_generation_call","action":"generate","agent":{"agent_name":"fixture"},"background":"transparent","error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","moderation_details":{"categories":["fixture"],"moderation_stage":"input"}},"output_format":"png","quality":"low","revised_prompt":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","action":{"command":["fixture"],"env":{"fixture":"fixture"},"type":"exec","timeout_ms":1,"user":"fixture","working_directory":"fixture"},"call_id":"fixture","status":"in_progress","type":"local_shell_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","output":"fixture","type":"local_shell_call_output","agent":{"agent_name":"fixture"},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","type":"shell_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"environment":{"fixture":true},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","output":[{"outcome":{"type":"timeout"},"stderr":"fixture","stdout":"fixture"}],"type":"shell_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"max_output_length":1,"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","operation":{"fixture":true},"status":"in_progress","type":"apply_patch_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","status":"completed","type":"apply_patch_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"output":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","server_label":"fixture","tools":[{"input_schema":{"fixture":true},"name":"fixture","annotations":{"fixture":true},"description":"fixture"}],"type":"mcp_list_tools","agent":{"agent_name":"fixture"},"error":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_approval_request","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"approval_request_id":"fixture","approve":true,"type":"mcp_approval_response","id":"fixture","agent":{"agent_name":"fixture"},"reason":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_call","agent":{"agent_name":"fixture"},"approval_request_id":"fixture","error":{"fixture":true},"output":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"type":"direct"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"type":"compaction_trigger","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","agent":{"agent_name":"fixture"},"type":"item_reference"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","call_id":"fixture","code":"fixture","fingerprint":"fixture","type":"program","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","call_id":"fixture","result":"fixture","status":"completed","type":"program_output","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"content":[{"fixture":true}],"role":"user","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","output":[{"fixture":true}],"type":"custom_tool_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","call_id":"fixture","execution":"client","type":"video_metadata_call","agent":{"agent_name":"fixture"},"file_id":"fixture","video_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"id":"fixture","call_id":"fixture","end_seconds":0.5,"execution":"client","modalities":["frames"],"start_seconds":0.5,"status":"completed","type":"video_read_call","agent":{"agent_name":"fixture"},"compression":0.5,"file_id":"fixture","frames":{"fps":0.5,"crop":{"height":1,"width":1,"x":1,"y":1},"size":{"height":1,"width":1}},"video_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","output":{"fixture":true},"type":"video_metadata_call_output","id":"fixture","agent":{"agent_name":"fixture"},"execution":"client"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseInputItem>(
        r#"{"call_id":"fixture","execution":"client","output":{"fixture":true},"status":"completed","type":"video_read_call_output","id":"fixture","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2Shape5CE3F01CE706FDBE() {
    Check::<PublicBetaBetaResponseInputMessageContentList>(
        r#"[{"fixture":true}]"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2ShapeB2101841A75FC0F9() {
    Check::<GenBetaBetaResponseInputMessageItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"user","type":"message","agent":{"agent_name":"fixture"},"status":"in_progress"}"#,
        &["id", "content", "role", "type"],
        &[],
        &[],
        &["id", "role", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeA274E455264CBE2F() {
    Check::<GenBetaBetaResponseInputText>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicBetaPublic2Shape2C8FE302E4E5459F() {
    Check::<GenBetaBetaResponseInputTextContent>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicBetaPublic2ShapeAC31A3A1157D8E22() {
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"user","type":"message","agent":{"agent_name":"fixture"},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","agent":{"agent_name":"fixture"},"results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"button":"left","type":"click","x":1,"y":1,"keys":["fixture"]},"actions":[{"fixture":true}],"agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"status":"completed","type":"computer_call_output","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"agent":{"agent_name":"fixture"},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","action":{"type":"search","queries":["fixture"],"query":"fixture","sources":[{"fixture":true}]},"status":"in_progress","type":"web_search_call","agent":{"agent_name":"fixture"},"results":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress","created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","output":"fixture","status":"in_progress","type":"function_call_output","agent":{"agent_name":"fixture"},"call_id":"fixture","caller":{"type":"direct"},"created_by":"fixture","name":"fixture","namespace":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","author":"fixture","content":[{"fixture":true}],"recipient":"fixture","type":"agent_message","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","action":"spawn_agent","arguments":"fixture","call_id":"fixture","type":"multi_agent_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","action":"spawn_agent","call_id":"fixture","output":[{"annotations":[{"fixture":true}],"text":"fixture","type":"output_text","logprobs":[{"fixture":true}]}],"type":"multi_agent_call_output","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","arguments":{"fixture":true},"call_id":"fixture","execution":"server","status":"in_progress","type":"tool_search_call","agent":{"agent_name":"fixture"},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","execution":"server","status":"in_progress","tools":[{"fixture":true}],"type":"tool_search_output","agent":{"agent_name":"fixture"},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","role":"unknown","tools":[{"fixture":true}],"type":"additional_tools","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","type":"configuration_update","agent":{"agent_name":"fixture"},"reasoning":{"effort":"none","experimental":{"persistent":{"deadline":"24h"}}},"text":{"format":{"fixture":true}},"tools":{"replace":[{"fixture":true}]}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","summary":[{"text":"fixture","type":"summary_text"}],"type":"reasoning","agent":{"agent_name":"fixture"},"content":[{"text":"fixture","type":"reasoning_text"}],"encrypted_content":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","deadline":"fixture","reason":"activated","type":"reasoning_deadline","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","code":"fixture","fingerprint":"fixture","type":"program","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","result":"fixture","status":"completed","type":"program_output","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","encrypted_content":"fixture","type":"compaction","agent":{"agent_name":"fixture"},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","result":"fixture","status":"in_progress","type":"image_generation_call","action":"generate","agent":{"agent_name":"fixture"},"background":"transparent","error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","moderation_details":{"categories":["fixture"],"moderation_stage":"input"}},"output_format":"png","quality":"low","revised_prompt":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","action":{"command":["fixture"],"env":{"fixture":"fixture"},"type":"exec","timeout_ms":1,"user":"fixture","working_directory":"fixture"},"call_id":"fixture","status":"in_progress","type":"local_shell_call","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","output":"fixture","type":"local_shell_call_output","agent":{"agent_name":"fixture"},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","environment":{"type":"local"},"status":"in_progress","type":"shell_call","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","max_output_length":1,"output":[{"outcome":{"fixture":true},"stderr":"fixture","stdout":"fixture","created_by":"fixture"}],"status":"in_progress","type":"shell_call_output","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","operation":{"diff":"fixture","path":"fixture","type":"create_file"},"status":"in_progress","type":"apply_patch_call","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","status":"completed","type":"apply_patch_call_output","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"created_by":"fixture","output":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","server_label":"fixture","tools":[{"input_schema":{"fixture":true},"name":"fixture","annotations":{"fixture":true},"description":"fixture"}],"type":"mcp_list_tools","agent":{"agent_name":"fixture"},"error":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_approval_request","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","approval_request_id":"fixture","approve":true,"type":"mcp_approval_response","agent":{"agent_name":"fixture"},"reason":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_call","agent":{"agent_name":"fixture"},"approval_request_id":"fixture","error":{"fixture":true},"output":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","agent":{"agent_name":"fixture"},"async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress","created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"type":"direct"},"status":"in_progress","created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","execution":"client","type":"video_metadata_call","agent":{"agent_name":"fixture"},"file_id":"fixture","video_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","status":"in_progress","type":"video_read_call","agent":{"agent_name":"fixture"},"compression":0.5,"end_seconds":0.5,"execution":"client","file_id":"fixture","frames":{"fps":0.5,"crop":{"height":1,"width":1,"x":1,"y":1},"size":{"height":1,"width":1}},"modalities":["frames"],"start_seconds":0.5,"video_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","execution":"client","output":{"fixture":true},"type":"video_metadata_call_output","agent":{"agent_name":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaBetaResponseItem>(
        r#"{"id":"fixture","call_id":"fixture","execution":"client","status":"in_progress","type":"video_read_call_output","agent":{"agent_name":"fixture"},"output":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic2Shape4556AFDE557C5838() {
    Check::<GenBetaBetaResponseLocalEnvironment>(
        r#"{"type":"local"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic2Shape41B775B86B1AB0F2() {
    Check::<GenBetaBetaResponseMcpCallArgumentsDeltaEvent>(
        r#"{"delta":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.mcp_call_arguments.delta","agent":{"agent_name":"fixture"}}"#,
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
        &[],
        &[],
        &[
            "delta",
            "item_id",
            "output_index",
            "sequence_number",
            "type",
        ],
    );
}
