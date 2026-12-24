// Native source-derived codec and presence assertions.
use openai::ResponsePublic1Types::*;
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
fn PublicResponsePublic1Shape6DB6F311C5D17B58() {
    Check::<GenResponsesApplyPatchTool>(
        r#"{"type":"apply_patch","allowed_callers":["direct"]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeC156D21748E97711() {
    Check::<GenResponsesClockTool>(r#"{"type":"clock"}"#, &["type"], &[], &[], &["type"]);
}
#[test]
fn PublicResponsePublic1Shape5C672DF84D03E2D8() {
    Check::<GenResponsesCompactedResponse>(
        r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"fixture":true}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#,
        &["id", "created_at", "object", "output", "usage"],
        &[],
        &[],
        &["id", "created_at", "object", "usage"],
    );
}
#[test]
fn PublicResponsePublic1Shape37B3C13F5551654E() {
    Check::<PublicResponsesComputerAction>(
        r#"{"button":"left","type":"click","x":1,"y":1,"keys":["fixture"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1Shape2BF9219C44A006C4() {
    Check::<PublicResponsesComputerActionList>(r#"[{"fixture":true}]"#, &[], &[], &[], &[]);
}
#[test]
fn PublicResponsePublic1ShapeA6689D919F903109() {
    Check::<GenResponsesComputerTool>(r#"{"type":"computer"}"#, &["type"], &[], &[], &["type"]);
}
#[test]
fn PublicResponsePublic1Shape11D996E95F2205DA() {
    Check::<GenResponsesComputerUsePreviewTool>(
        r#"{"display_height":1,"display_width":1,"environment":"windows","type":"computer_use_preview"}"#,
        &["display_height", "display_width", "environment", "type"],
        &[],
        &[],
        &["display_height", "display_width", "environment", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape678B7914EFE01E4D() {
    Check::<GenResponsesContainerAuto>(
        r#"{"type":"container_auto","file_ids":["fixture"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"fixture":true}]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1Shape2A1F18F0D0B50EE7() {
    Check::<GenResponsesContainerNetworkPolicyAllowlist>(
        r#"{"allowed_domains":["fixture"],"type":"allowlist","domain_secrets":[{"fixture":true}]}"#,
        &["allowed_domains", "type"],
        &[],
        &[],
        &["allowed_domains", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape9DF56037A106BE05() {
    Check::<GenResponsesContainerNetworkPolicyDisabled>(
        r#"{"type":"disabled"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeD3610A17B67E748F() {
    Check::<GenResponsesContainerNetworkPolicyDomainSecret>(
        r#"{"domain":"fixture","name":"fixture","value":"fixture"}"#,
        &["domain", "name", "value"],
        &[],
        &[],
        &["domain", "name", "value"],
    );
}
#[test]
fn PublicResponsePublic1Shape511EC209BFBAE204() {
    Check::<GenResponsesContainerReference>(
        r#"{"container_id":"fixture","type":"container_reference"}"#,
        &["container_id", "type"],
        &[],
        &[],
        &["container_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape223FB97F9C11F69C() {
    Check::<GenResponsesCustomTool>(
        r#"{"name":"fixture","type":"custom","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","format":{"type":"text"}}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape2DAB38D5ECC145D4() {
    Check::<GenResponsesCustomToolReference>(
        r#"{"name":"fixture","type":"custom","namespace":"fixture"}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape0518E99CBE8659B2() {
    Check::<GenResponsesEasyInputMessage>(
        r#"{"content":"fixture","role":"user","phase":"commentary","type":"message"}"#,
        &["content", "role"],
        &[],
        &[],
        &["role"],
    );
}
#[test]
fn PublicResponsePublic1Shape8114A0F549C0F796() {
    Check::<GenResponsesFileSearchTool>(
        r#"{"type":"file_search","vector_store_ids":["fixture"],"filters":{"key":"fixture","type":"eq","value":{"fixture":true}},"max_num_results":1,"ranking_options":{"hybrid_search":{"embedding_weight":0.5,"text_weight":0.5},"ranker":"auto","score_threshold":0.5}}"#,
        &["type", "vector_store_ids"],
        &[],
        &[],
        &["type", "vector_store_ids"],
    );
}
#[test]
fn PublicResponsePublic1ShapeA3057C74FFD1816D() {
    Check::<GenResponsesFunctionShellTool>(
        r#"{"type":"shell","allowed_callers":["direct"],"environment":{"type":"container_auto","file_ids":["fixture"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"fixture":true}]}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeE8C903592C095327() {
    Check::<GenResponsesFunctionTool>(
        r#"{"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape4CCDF63DA54B9979() {
    Check::<GenResponsesFunctionToolReference>(
        r#"{"name":"fixture","type":"function","namespace":"fixture"}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape6005519F2DDA45B5() {
    Check::<GenResponsesHostedToolReference>(
        r#"{"type":"code_interpreter"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeC096A5BB1EA32D0F() {
    Check::<PublicResponsesImageDetail>(r#""low""#, &[], &[], &[], &[]);
    Check::<PublicResponsesImageDetail>(r#""high""#, &[], &[], &[], &[]);
    Check::<PublicResponsesImageDetail>(r#""auto""#, &[], &[], &[], &[]);
    Check::<PublicResponsesImageDetail>(r#""original""#, &[], &[], &[], &[]);
}
#[test]
fn PublicResponsePublic1Shape1F3F2BB605B791D5() {
    Check::<GenResponsesIncrementalToolUpdate>(
        r#"{"add":[{"fixture":true}],"remove":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1Shape9DCF2CE0D3957D09() {
    Check::<GenResponsesInlineSkill>(
        r#"{"description":"fixture","name":"fixture","source":{"data":"fixture","media_type":"application/zip","type":"base64"},"type":"inline"}"#,
        &["description", "name", "source", "type"],
        &[],
        &[],
        &["description", "name", "source", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape0BBF89C344F70860() {
    Check::<GenResponsesInlineSkillSource>(
        r#"{"data":"fixture","media_type":"application/zip","type":"base64"}"#,
        &["data", "media_type", "type"],
        &[],
        &[],
        &["data", "media_type", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape13311F383BA29BAD() {
    Check::<GenResponsesInputTokenCountResponse>(
        r#"{"input_tokens":1,"object":"response.input_tokens"}"#,
        &["input_tokens", "object"],
        &[],
        &[],
        &["input_tokens", "object"],
    );
}
#[test]
fn PublicResponsePublic1ShapeDDDF864F472AC6C4() {
    Check::<GenResponsesLocalEnvironment>(
        r#"{"type":"local","skills":[{"fixture":true}]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1Shape3F6D1E3A2EE323CB() {
    Check::<GenResponsesLocalSkill>(
        r#"{"description":"fixture","name":"fixture","path":"fixture"}"#,
        &["description", "name", "path"],
        &[],
        &[],
        &["description", "name", "path"],
    );
}
#[test]
fn PublicResponsePublic1ShapeEFEE69C9EEFB8F70() {
    Check::<PublicResponsesMcpToolCallError>(
        r#"{"code":1,"message":"fixture","type":"mcp_protocol_error"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1ShapeDFDFE9F2514D1CE2() {
    Check::<GenResponsesMcpToolReference>(
        r#"{"server_label":"fixture","type":"mcp","name":"fixture"}"#,
        &["server_label", "type"],
        &[],
        &[],
        &["server_label", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeA720DAA195D74993() {
    Check::<GenResponsesNamespaceTool>(
        r#"{"description":"fixture","name":"fixture","tools":[{"fixture":true}],"type":"namespace"}"#,
        &["description", "name", "tools", "type"],
        &[],
        &[],
        &["description", "name", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape47ED6A02EE4E7E83() {
    Check::<GenResponsesNamespaceToolReference>(
        r#"{"name":"fixture","type":"namespace"}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape7FDD73BC05EE3AAC() {
    Check::<GenResponsesReplaceToolUpdate>(
        r#"{"replace":[{"fixture":true}]}"#,
        &["replace"],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1ShapeC0C3B93480FFD72A() {
    Check::<PublicResponsesReplayTool>(
        r#"{"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1Shape84B4A9D4597849CC() {
    Check::<GenResponsesResponse>(
        r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        &[
            "id",
            "created_at",
            "model",
            "object",
            "output",
            "parallel_tool_calls",
            "tool_choice",
            "tools",
        ],
        &[],
        &[],
        &["id", "created_at", "object", "parallel_tool_calls"],
    );
}
#[test]
fn PublicResponsePublic1ShapeD025D1F0E303F604() {
    Check::<GenResponsesResponseApplyPatchToolCall>(
        r#"{"id":"fixture","call_id":"fixture","operation":{"diff":"fixture","path":"fixture","type":"create_file"},"status":"in_progress","type":"apply_patch_call","caller":{"type":"direct"},"created_by":"fixture"}"#,
        &["id", "call_id", "operation", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape86EC6A7956830312() {
    Check::<GenResponsesResponseApplyPatchToolCallOutput>(
        r#"{"id":"fixture","call_id":"fixture","status":"completed","type":"apply_patch_call_output","caller":{"type":"direct"},"created_by":"fixture","output":"fixture"}"#,
        &["id", "call_id", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape5631717106D5552A() {
    Check::<GenResponsesResponseAudioDeltaEvent>(
        r#"{"delta":"fixture","sequence_number":1,"type":"response.audio.delta"}"#,
        &["delta", "sequence_number", "type"],
        &[],
        &[],
        &["delta", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape433CFAF0FAA131E6() {
    Check::<GenResponsesResponseAudioDoneEvent>(
        r#"{"sequence_number":1,"type":"response.audio.done"}"#,
        &["sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape99F8143EC617F458() {
    Check::<GenResponsesResponseAudioTranscriptDeltaEvent>(
        r#"{"delta":"fixture","sequence_number":1,"type":"response.audio.transcript.delta"}"#,
        &["delta", "sequence_number", "type"],
        &[],
        &[],
        &["delta", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeCE956DA7D850AB20() {
    Check::<GenResponsesResponseAudioTranscriptDoneEvent>(
        r#"{"sequence_number":1,"type":"response.audio.transcript.done"}"#,
        &["sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape4FBDD94E126E32F0() {
    Check::<GenResponsesResponseClientVideoReference>(
        r#"{"execution":"client","type":"input_video_reference","video_id":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["execution", "type", "video_id"],
        &[],
        &[],
        &["execution", "type", "video_id"],
    );
}
#[test]
fn PublicResponsePublic1ShapeC63F028304D1EAAE() {
    Check::<GenResponsesResponseClockCall>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call"}"#,
        &["id", "call_id", "type"],
        &[],
        &[],
        &["id", "call_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape3A41738B8CB6A5E8() {
    Check::<GenResponsesResponseClockCallOutput>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output"}"#,
        &["id", "call_id", "output", "type"],
        &[],
        &[],
        &["id", "call_id", "output", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape2530F5964B880A3E() {
    Check::<GenResponsesResponseClockCallOutputParam>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output"}"#,
        &["id", "call_id", "output", "type"],
        &[],
        &[],
        &["id", "call_id", "output", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape5966E4EA7B33ECCE() {
    Check::<GenResponsesResponseClockCallParam>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call"}"#,
        &["id", "call_id", "type"],
        &[],
        &[],
        &["id", "call_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape0E36606CBD320166() {
    Check::<GenResponsesResponseCodeInterpreterCallCodeDeltaEvent>(
        r#"{"delta":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call_code.delta"}"#,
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
fn PublicResponsePublic1Shape260BFC2CD9049049() {
    Check::<GenResponsesResponseCodeInterpreterCallCodeDoneEvent>(
        r#"{"code":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call_code.done"}"#,
        &["code", "item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["code", "item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape6317EDD4ECE0B360() {
    Check::<GenResponsesResponseCodeInterpreterCallCompletedEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call.completed"}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeE2B914158FCF1D1E() {
    Check::<GenResponsesResponseCodeInterpreterCallInProgressEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call.in_progress"}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeDCAB54C7FF83408F() {
    Check::<GenResponsesResponseCodeInterpreterCallInterpretingEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.code_interpreter_call.interpreting"}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeFC3B1BF7DDECCE76() {
    Check::<GenResponsesResponseCodeInterpreterToolCall>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call"}"#,
        &["id", "container_id", "status", "type"],
        &[],
        &[],
        &["id", "container_id", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeE17CC856F3A779E8() {
    Check::<GenResponsesResponseCompactionCompactingEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.compaction.compacting"}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape3B5D125869501B7B() {
    Check::<GenResponsesResponseCompactionItem>(
        r#"{"id":"fixture","encrypted_content":"fixture","type":"compaction","created_by":"fixture"}"#,
        &["id", "encrypted_content", "type"],
        &[],
        &[],
        &["id", "encrypted_content", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape199B4BCFE9F0C1D9() {
    Check::<GenResponsesResponseCompactionItemParam>(
        r#"{"encrypted_content":"fixture","type":"compaction","id":"fixture"}"#,
        &["encrypted_content", "type"],
        &[],
        &[],
        &["encrypted_content", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape64075335EC5F39BC() {
    Check::<GenResponsesResponseCompletedEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.completed"}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape2047B23E4DDDBF8D() {
    Check::<GenResponsesResponseComputerToolCall>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"button":"left","type":"click","x":1,"y":1,"keys":["fixture"]},"actions":[{"fixture":true}]}"#,
        &["id", "call_id", "pending_safety_checks", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "pending_safety_checks", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape3F9BEF1EC4BB34BB() {
    Check::<GenResponsesResponseComputerToolCallOutputItem>(
        r#"{"id":"fixture","call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"status":"completed","type":"computer_call_output","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"created_by":"fixture"}"#,
        &["id", "call_id", "output", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "output", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeE05A5E03500B7826() {
    Check::<GenResponsesResponseComputerToolCallOutputScreenshot>(
        r#"{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1Shape73B950EB4CB489DC() {
    Check::<GenResponsesResponseConfigurationUpdateItem>(
        r#"{"id":"fixture","type":"configuration_update","reasoning":{"effort":"none","experimental":{"persistent":{"deadline":"24h"}}},"text":{"format":{"fixture":true}},"tools":{"replace":[{"fixture":true}]}}"#,
        &["id", "type"],
        &[],
        &[],
        &["id", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape3B06463CBB04D300() {
    Check::<GenResponsesResponseConfigurationUpdateItemParam>(
        r#"{"type":"configuration_update","id":"fixture","reasoning":{"effort":"none","experimental":{"persistent":{"deadline":"24h"}}},"text":{"format":{"fixture":true}},"tools":{"replace":[{"fixture":true}]}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1Shape66CD8EC04B46A296() {
    Check::<GenResponsesResponseContainerReference>(
        r#"{"container_id":"fixture","type":"container_reference"}"#,
        &["container_id", "type"],
        &[],
        &[],
        &["container_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape3A51C9F2DD38DC67() {
    Check::<GenResponsesResponseContentPartAddedEvent>(
        r#"{"content_index":1,"item_id":"fixture","output_index":1,"part":{"annotations":[{"fixture":true}],"text":"fixture","type":"output_text","logprobs":[{"fixture":true}]},"sequence_number":1,"type":"response.content_part.added"}"#,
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
fn PublicResponsePublic1ShapeD7AF4C53A47918AE() {
    Check::<GenResponsesResponseContentPartBufferAppendEvent>(
        r#"{"buffer_id":"fixture","data":"fixture","type":"content_part_buffer.append","stream_id":"fixture"}"#,
        &["buffer_id", "data", "type"],
        &[],
        &[],
        &["buffer_id", "data", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape0B7A671D89A9933F() {
    Check::<GenResponsesResponseContentPartBufferAppendedEvent>(
        r#"{"buffer_id":"fixture","expires_at":1,"type":"content_part_buffer.appended","stream_id":"fixture"}"#,
        &["buffer_id", "expires_at", "type"],
        &[],
        &[],
        &["buffer_id", "expires_at", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeDE46FA1256DA2079() {
    Check::<GenResponsesResponseContentPartBufferAudio>(
        r#"{"format":{"type":"audio/wav"},"type":"input_audio"}"#,
        &["format", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeBE0472D97AD38C39() {
    Check::<GenResponsesResponseContentPartBufferCreateEvent>(
        r#"{"buffer_id":"fixture","content":{"format":{"type":"audio/wav"},"type":"input_audio"},"type":"content_part_buffer.create","stream_id":"fixture"}"#,
        &["buffer_id", "content", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape75B7B040496E2548() {
    Check::<GenResponsesResponseContentPartBufferCreatedEvent>(
        r#"{"buffer_id":"fixture","content":{"format":{"type":"audio/wav"},"type":"input_audio"},"expires_at":1,"type":"content_part_buffer.created","stream_id":"fixture"}"#,
        &["buffer_id", "content", "expires_at", "type"],
        &[],
        &[],
        &["buffer_id", "expires_at", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeAAA2FFDD358D287D() {
    Check::<GenResponsesResponseContentPartBufferDeleteEvent>(
        r#"{"buffer_id":"fixture","type":"content_part_buffer.delete","stream_id":"fixture"}"#,
        &["buffer_id", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape6B36B8D431C0A061() {
    Check::<GenResponsesResponseContentPartBufferDeletedEvent>(
        r#"{"buffer_id":"fixture","type":"content_part_buffer.deleted","stream_id":"fixture"}"#,
        &["buffer_id", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeEB19E91F906BA952() {
    Check::<GenResponsesResponseContentPartBufferReference>(
        r#"{"buffer_id":"fixture","type":"content_part_buffer_reference"}"#,
        &["buffer_id", "type"],
        &[],
        &[],
        &["buffer_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeBF6049F3F6B56F68() {
    Check::<GenResponsesResponseContentPartDoneEvent>(
        r#"{"content_index":1,"item_id":"fixture","output_index":1,"part":{"annotations":[{"fixture":true}],"text":"fixture","type":"output_text","logprobs":[{"fixture":true}]},"sequence_number":1,"type":"response.content_part.done"}"#,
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
fn PublicResponsePublic1Shape91C000A99536B147() {
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"content":{"fixture":true},"role":"user","phase":"commentary","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"content":[{"fixture":true}],"role":"user","status":"in_progress","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"fixture":true},"actions":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"type":"computer_call_output","id":"fixture","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","action":{"fixture":true},"status":"in_progress","type":"web_search_call","results":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"output":{"fixture":true},"type":"function_call_output","id":"fixture","call_id":"fixture","caller":{"fixture":true},"name":"fixture","namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"arguments":{"fixture":true},"type":"tool_search_call","id":"fixture","call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"tools":[{"fixture":true}],"type":"tool_search_output","id":"fixture","call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"role":"developer","tools":[{"fixture":true}],"type":"additional_tools","id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"type":"configuration_update","id":"fixture","reasoning":{"effort":{"fixture":true},"experimental":{"persistent":{"fixture":true}}},"text":{"format":{"fixture":true}},"tools":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","summary":[{"text":"fixture","type":"summary_text"}],"type":"reasoning","content":[{"text":"fixture","type":"reasoning_text"}],"encrypted_content":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","deadline":"fixture","reason":"activated","type":"reasoning_deadline"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","type":"clock_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","output":"fixture","type":"clock_call_output"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"encrypted_content":"fixture","type":"compaction","id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","result":"fixture","status":"in_progress","type":"image_generation_call","action":"generate","background":"transparent","error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","moderation_details":{"categories":["fixture"],"moderation_stage":"input"}},"output_format":"png","quality":"low","revised_prompt":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","action":{"command":["fixture"],"env":{"fixture":"fixture"},"type":"exec","timeout_ms":1,"user":"fixture","working_directory":"fixture"},"call_id":"fixture","status":"in_progress","type":"local_shell_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","output":"fixture","type":"local_shell_call_output","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","type":"shell_call","id":"fixture","caller":{"fixture":true},"environment":{"fixture":true},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":[{"outcome":{"fixture":true},"stderr":"fixture","stdout":"fixture"}],"type":"shell_call_output","id":"fixture","caller":{"fixture":true},"max_output_length":1,"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"call_id":"fixture","operation":{"fixture":true},"status":"in_progress","type":"apply_patch_call","id":"fixture","caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"call_id":"fixture","status":"completed","type":"apply_patch_call_output","id":"fixture","caller":{"fixture":true},"output":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","server_label":"fixture","tools":[{"input_schema":{"fixture":true},"name":"fixture","annotations":{"fixture":true},"description":"fixture"}],"type":"mcp_list_tools","error":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_approval_request"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"approval_request_id":"fixture","approve":true,"type":"mcp_approval_response","id":"fixture","reason":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_call","approval_request_id":"fixture","error":{"fixture":true},"output":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"type":"compaction_trigger","id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","type":"item_reference"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","code":"fixture","fingerprint":"fixture","type":"program"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","result":"fixture","status":"completed","type":"program_output"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextInputItemParam>(
        r#"{"call_id":"fixture","output":[{"fixture":true}],"type":"custom_tool_call_output","id":"fixture","caller":{"fixture":true},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1ShapeE782334B80595FD3() {
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"async":true,"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"file_search","vector_store_ids":["fixture"],"filters":{"fixture":true},"max_num_results":1,"ranking_options":{"hybrid_search":{"embedding_weight":0.5,"text_weight":0.5},"ranker":"auto","score_threshold":0.5}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(r#"{"type":"computer"}"#, &[], &[], &[], &[]);
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"display_height":1,"display_width":1,"environment":"windows","type":"computer_use_preview"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"web_search","external_web_access":true,"filters":{"allowed_domains":["fixture"]},"image_settings":{"caption":true,"max_results":1},"search_content_types":["text"],"search_context_size":"low","user_location":{"city":"fixture","country":"fixture","region":"fixture","timezone":"fixture","type":"approximate"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"server_label":"fixture","type":"mcp","allowed_callers":["direct"],"allowed_tools":{"fixture":true},"authorization":"fixture","connector_id":"connector_dropbox","defer_loading":true,"headers":{"fixture":"fixture"},"require_approval":{"fixture":true},"server_description":"fixture","server_url":"fixture","tunnel_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"container":{"fixture":true},"type":"code_interpreter","allowed_callers":["direct"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(r#"{"type":"clock"}"#, &[], &[], &[], &[]);
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"programmatic_tool_calling"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"image_generation","action":"generate","background":"transparent","complexity":"low","frame_count":1,"frame_duration_ms":1,"input_fidelity":"high","input_image_mask":{"file_id":"fixture","image_url":"fixture"},"model":"fixture","moderation":"auto","output_compression":1,"output_format":"png","partial_images":1,"quality":"low","size":"fixture","svg":{"model":"fixture","reasoning":{"effort":"none"}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"local_shell"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"shell","allowed_callers":["direct"],"environment":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"async":true,"name":"fixture","type":"custom","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","format":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"description":"fixture","name":"fixture","tools":[{"fixture":true}],"type":"namespace"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"tool_search","description":"fixture","execution":"server","parameters":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"web_search_preview","search_content_types":["text"],"search_context_size":"low","user_location":{"type":"approximate","city":"fixture","country":"fixture","region":"fixture","timezone":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicResponsesResponseContextToolParam>(
        r#"{"type":"apply_patch","allowed_callers":["direct"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1ShapeC6A80F3F55A9D02F() {
    Check::<GenResponsesResponseConversationParam>(
        r#"{"id":"fixture"}"#,
        &["id"],
        &[],
        &[],
        &["id"],
    );
}
#[test]
fn PublicResponsePublic1ShapeD37AD4EBA9F8D649() {
    Check::<GenResponsesResponseCreatedEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.created"}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeCBE626074DB1E131() {
    Check::<GenResponsesResponseCurrentTimeReminder>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder"}"#,
        &["id", "current_time", "type"],
        &[],
        &[],
        &["id", "current_time", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape993D5BC5266EDF2A() {
    Check::<GenResponsesResponseCurrentTimeReminderParam>(
        r#"{"id":"fixture","current_time":"fixture","type":"current_time_reminder"}"#,
        &["id", "current_time", "type"],
        &[],
        &[],
        &["id", "current_time", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeA31275C893EB2942() {
    Check::<GenResponsesResponseCustomToolCall>(
        r#"{"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","async":true,"caller":{"type":"direct"},"namespace":"fixture"}"#,
        &["call_id", "input", "name", "type"],
        &[],
        &[],
        &["call_id", "input", "name", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeB263495F558FF04B() {
    Check::<GenResponsesResponseCustomToolCallInputDeltaEvent>(
        r#"{"delta":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.custom_tool_call_input.delta"}"#,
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
fn PublicResponsePublic1Shape6385D1912D33B70E() {
    Check::<GenResponsesResponseCustomToolCallInputDoneEvent>(
        r#"{"input":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.custom_tool_call_input.done"}"#,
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
fn PublicResponsePublic1Shape708A3D0837BA4F86() {
    Check::<GenResponsesResponseCustomToolCallItem>(
        r#"{"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress","created_by":"fixture"}"#,
        &["call_id", "input", "name", "type", "id", "status"],
        &[],
        &[],
        &["call_id", "input", "name", "type", "id", "status"],
    );
}
#[test]
fn PublicResponsePublic1Shape59CD8F598DD41077() {
    Check::<GenResponsesResponseCustomToolCallOutput>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","caller":{"type":"direct"}}"#,
        &["call_id", "output", "type"],
        &[],
        &[],
        &["call_id", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeB58BCE0C3745C39E() {
    Check::<GenResponsesResponseCustomToolCallOutputItem>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","caller":{"type":"direct"},"status":"in_progress","created_by":"fixture"}"#,
        &["call_id", "output", "type", "id", "status"],
        &[],
        &[],
        &["call_id", "type", "id", "status"],
    );
}
#[test]
fn PublicResponsePublic1Shape3CE1096844C627AA() {
    Check::<GenResponsesResponseError>(
        r#"{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"}"#,
        &["code", "message"],
        &[],
        &[],
        &["code", "message"],
    );
}
#[test]
fn PublicResponsePublic1Shape0A663C47C0BF13F0() {
    Check::<GenResponsesResponseErrorEvent>(
        r#"{"code":"fixture","message":"fixture","param":"fixture","sequence_number":1,"type":"error"}"#,
        &["message", "sequence_number", "type"],
        &[],
        &[],
        &["message", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeB83B3FC1976CE8A6() {
    Check::<GenResponsesResponseFailedEvent>(
        r#"{"response":{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"},"sequence_number":1,"type":"response.failed"}"#,
        &["response", "sequence_number", "type"],
        &[],
        &[],
        &["sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape16BBFE4F5BD8ECB3() {
    Check::<GenResponsesResponseFileSearchCallCompletedEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.file_search_call.completed"}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeD34CC40AC1E42BB4() {
    Check::<GenResponsesResponseFileSearchCallInProgressEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.file_search_call.in_progress"}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape6A707A54595C0C70() {
    Check::<GenResponsesResponseFileSearchCallSearchingEvent>(
        r#"{"item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.file_search_call.searching"}"#,
        &["item_id", "output_index", "sequence_number", "type"],
        &[],
        &[],
        &["item_id", "output_index", "sequence_number", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape5A9759CF9C15048F() {
    Check::<GenResponsesResponseFileSearchToolCall>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &["id", "queries", "status", "type"],
        &[],
        &[],
        &["id", "queries", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape0AE53C08821E6BC0() {
    Check::<PublicResponsesResponseFormatTextConfig>(r#"{"type":"text"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicResponsePublic1Shape7E37CD5186D57F93() {
    Check::<GenResponsesResponseFormatTextJSONSchemaConfig>(
        r#"{"name":"fixture","schema":{"fixture":{"fixture":true}},"type":"json_schema","description":"fixture","strict":true}"#,
        &["name", "schema", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeA57BFB28A94D5D88() {
    Check::<GenResponsesResponseFunctionCallArgumentsDeltaEvent>(
        r#"{"delta":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.function_call_arguments.delta"}"#,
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
fn PublicResponsePublic1ShapeD5839C883DE2CABD() {
    Check::<GenResponsesResponseFunctionCallArgumentsDoneEvent>(
        r#"{"arguments":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.function_call_arguments.done"}"#,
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
fn PublicResponsePublic1Shape87FC52F7F2609458() {
    Check::<PublicResponsesResponseFunctionCallOutputItem>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1Shape4D673AD72C842EC5() {
    Check::<PublicResponsesResponseFunctionCallOutputItemList>(
        r#"[{"fixture":true}]"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicResponsePublic1Shape6EBA1CEE871F05CE() {
    Check::<GenResponsesResponseFunctionShellCallOutputContent>(
        r#"{"outcome":{"type":"timeout"},"stderr":"fixture","stdout":"fixture"}"#,
        &["outcome", "stderr", "stdout"],
        &[],
        &[],
        &["stderr", "stdout"],
    );
}
#[test]
fn PublicResponsePublic1Shape78EDC8E3EF43A405() {
    Check::<GenResponsesResponseFunctionShellToolCall>(
        r#"{"id":"fixture","action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","environment":{"type":"local"},"status":"in_progress","type":"shell_call","caller":{"type":"direct"},"created_by":"fixture"}"#,
        &["id", "action", "call_id", "status", "type"],
        &[],
        &[],
        &["id", "action", "call_id", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1Shape6B24E93B20BFFF47() {
    Check::<GenResponsesResponseFunctionShellToolCallOutput>(
        r#"{"id":"fixture","call_id":"fixture","max_output_length":1,"output":[{"outcome":{"fixture":true},"stderr":"fixture","stdout":"fixture","created_by":"fixture"}],"status":"in_progress","type":"shell_call_output","caller":{"type":"direct"},"created_by":"fixture"}"#,
        &["id", "call_id", "output", "status", "type"],
        &[],
        &[],
        &["id", "call_id", "status", "type"],
    );
}
#[test]
fn PublicResponsePublic1ShapeCAFB64774E5163F5() {
    Check::<GenResponsesResponseFunctionToolCall>(
        r#"{"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","async":true,"caller":{"type":"direct"},"namespace":"fixture","status":"in_progress"}"#,
        &["arguments", "call_id", "name", "type"],
        &[],
        &[],
        &["arguments", "call_id", "name", "type"],
    );
}
