// Native source-derived codec and presence assertions.
use openai::CommonPublicTypes::*;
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
fn PublicCommonPublicShapeAF896AF80111BB0E() {
    Check::<PublicEmptyAllModels>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape3C4526343A843E62() {
    Check::<PublicEmptyAudioModel>(r#""whisper-1""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioModel>(r#""gpt-transcribe""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioModel>(r#""gpt-4o-transcribe""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioModel>(r#""gpt-4o-mini-transcribe""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioModel>(r#""gpt-4o-mini-transcribe-2025-12-15""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioModel>(r#""gpt-4o-transcribe-diarize""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape78A7CE58B72D07A3() {
    Check::<PublicEmptyAudioResponseFormat>(r#""json""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioResponseFormat>(r#""text""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioResponseFormat>(r#""srt""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioResponseFormat>(r#""verbose_json""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioResponseFormat>(r#""vtt""#, &[], &[], &[], &[]);
    Check::<PublicEmptyAudioResponseFormat>(r#""diarized_json""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape9010B4FB0D97769D() {
    Check::<GenAutoFileChunkingStrategyParam>(r#"{"type":"auto"}"#, &["type"], &[], &[], &["type"]);
}
#[test]
fn PublicCommonPublicShape04A1FFA33DD1994F() {
    Check::<GenBatch>(
        r#"{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        &[
            "id",
            "completion_window",
            "created_at",
            "endpoint",
            "input_file_id",
            "object",
            "status",
        ],
        &[],
        &[],
        &[
            "id",
            "completion_window",
            "created_at",
            "endpoint",
            "input_file_id",
            "object",
            "status",
        ],
    );
}
#[test]
fn PublicCommonPublicShape3F835EE43287FD3E() {
    Check::<GenBatchError>(
        r#"{"code":"fixture","line":1,"message":"fixture","param":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape3407C9CF4E007333() {
    Check::<GenBatchRequestCounts>(
        r#"{"completed":1,"failed":1,"total":1}"#,
        &["completed", "failed", "total"],
        &[],
        &[],
        &["completed", "failed", "total"],
    );
}
#[test]
fn PublicCommonPublicShape7FD528C7E8114D30() {
    Check::<GenBatchUsage>(
        r#"{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}"#,
        &[
            "input_tokens",
            "input_tokens_details",
            "output_tokens",
            "output_tokens_details",
            "total_tokens",
        ],
        &[],
        &[],
        &[
            "input_tokens",
            "input_tokens_details",
            "output_tokens",
            "output_tokens_details",
            "total_tokens",
        ],
    );
}
#[test]
fn PublicCommonPublicShape3B9895F4CB850900() {
    Check::<PublicEmptyChatModel>(r#""gpt-6-astra""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-6.2-astra""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-6.3-astra""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-6.1-sol""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-6.2-sol""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-6.1-terra""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-6-sol""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-6-luna""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.6-sol""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.6-terra""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.6-luna""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.5""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.5-2026-04-23""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.4""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.4-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.4-nano""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.4-mini-2026-03-17""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.4-nano-2026-03-17""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.3-chat-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.2""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.2-2025-12-11""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.2-chat-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.2-pro""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.2-pro-2025-12-11""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.1""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.1-2025-11-13""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.1-codex""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.1-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5.1-chat-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5-nano""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5-2025-08-07""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5-mini-2025-08-07""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5-nano-2025-08-07""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-5-chat-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4.1""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4.1-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4.1-nano""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4.1-2025-04-14""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4.1-mini-2025-04-14""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4.1-nano-2025-04-14""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o4-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o4-mini-2025-04-16""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o3""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o3-2025-04-16""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o3-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o3-mini-2025-01-31""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o1""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o1-2024-12-17""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o1-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o1-preview-2024-09-12""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o1-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""o1-mini-2024-09-12""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-2024-11-20""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-2024-08-06""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-2024-05-13""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-audio-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-audio-mini-2025-12-15""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-audio-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-audio-preview-2024-10-01""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-audio-preview-2024-12-17""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-audio-preview-2025-06-03""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-mini-audio-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(
        r#""gpt-4o-mini-audio-preview-2024-12-17""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicEmptyChatModel>(r#""gpt-4o-search-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-mini-search-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-search-preview-2025-03-11""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(
        r#""gpt-4o-mini-search-preview-2025-03-11""#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicEmptyChatModel>(r#""chatgpt-4o-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""codex-mini-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4o-mini-2024-07-18""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-turbo""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-turbo-2024-04-09""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-0125-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-turbo-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-1106-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-vision-preview""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-0314""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-0613""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-32k""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-32k-0314""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-4-32k-0613""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-3.5-turbo""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-3.5-turbo-16k""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-3.5-turbo-0301""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-3.5-turbo-0613""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-3.5-turbo-1106""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-3.5-turbo-0125""#, &[], &[], &[], &[]);
    Check::<PublicEmptyChatModel>(r#""gpt-3.5-turbo-16k-0613""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape133079552DB8ABF3() {
    Check::<GenSharedComparisonFilter>(
        r#"{"key":"fixture","type":"eq","value":"fixture"}"#,
        &["key", "type", "value"],
        &[],
        &[],
        &["key", "type"],
    );
}
#[test]
fn PublicCommonPublicShape70878EF738BB016C() {
    Check::<GenSharedCompoundFilter>(
        r#"{"filters":[{"fixture":true}],"type":"and"}"#,
        &["filters", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape74EF825A10B99814() {
    Check::<GenCreateEmbeddingResponse>(
        r#"{"data":[{"embedding":[0.5],"index":1,"object":"embedding"}],"model":"fixture","object":"list","usage":{"prompt_tokens":1,"total_tokens":1}}"#,
        &["data", "model", "object", "usage"],
        &[],
        &[],
        &["data", "model", "object", "usage"],
    );
}
#[test]
fn PublicCommonPublicShape470357110454F096() {
    Check::<PublicEmptyCustomToolInputFormat>(r#"{"type":"text"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShapeB378DDA90E641DBF() {
    Check::<GenDecisionInputImageParam>(
        r#"{"image_url":"fixture","type":"input_image","detail":"low","prompt_cache_breakpoint":{"mode":"explicit"}}"#,
        &["image_url", "type"],
        &[],
        &[],
        &["image_url", "type"],
    );
}
#[test]
fn PublicCommonPublicShape017D531DE4794FA7() {
    Check::<GenSharedDecisionInputJSON>(
        r#"{"data":[{"fixture":{"fixture":true}}],"type":"input_json"}"#,
        &["data", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShapeB0ED6E9B938B82AC() {
    Check::<GenDecisionInputMessageParam>(
        r#"{"content":"fixture","role":"user","type":"message"}"#,
        &["content", "role"],
        &[],
        &["type"],
        &["role"],
    );
}
#[test]
fn PublicCommonPublicShape4FE44C2E43BCA6A4() {
    Check::<PublicEmptyDecisionInputPartUnionParam>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape180783D2271183FA() {
    Check::<GenDecisionInputTextParam>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit"}}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeE4EC7BEAAB9D4C43() {
    Check::<GenDecisionPromptCacheBreakpointParam>(
        r#"{"mode":"explicit"}"#,
        &["mode"],
        &[],
        &[],
        &["mode"],
    );
}
#[test]
fn PublicCommonPublicShapeCBD38EE95C5D2B67() {
    Check::<GenSharedDecisionQuestionInputImage>(
        r#"{"image_url":"fixture","type":"input_image","detail":"low"}"#,
        &["image_url", "type"],
        &[],
        &[],
        &["image_url", "type"],
    );
}
#[test]
fn PublicCommonPublicShape818DA1B7A14571A0() {
    Check::<PublicEmptyDecisionQuestionInputPart>(
        r#"{"text":"fixture","type":"input_text"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShapeA5FE61B4CBBB4FD7() {
    Check::<GenSharedDecisionQuestionInputText>(
        r#"{"text":"fixture","type":"input_text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicCommonPublicShape37700435B540D810() {
    Check::<GenEmbedding>(
        r#"{"embedding":[0.5],"index":1,"object":"embedding"}"#,
        &["embedding", "index", "object"],
        &[],
        &[],
        &["embedding", "index", "object"],
    );
}
#[test]
fn PublicCommonPublicShapeD5F9A4EFF145DD65() {
    Check::<PublicEmptyEmbeddingModel>(r#""text-embedding-ada-002""#, &[], &[], &[], &[]);
    Check::<PublicEmptyEmbeddingModel>(r#""text-embedding-3-small""#, &[], &[], &[], &[]);
    Check::<PublicEmptyEmbeddingModel>(r#""text-embedding-3-large""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShapeA1104BA6286CC05C() {
    Check::<GenSharedErrorObject>(
        r#"{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}}}"#,
        &["message", "type"],
        &[],
        &[],
        &["message", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeED88ADB7C0E34399() {
    Check::<GenEvalCustomDataSourceConfig>(
        r#"{"schema":{"fixture":{"fixture":true}},"type":"custom"}"#,
        &["schema", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape05DA61722E6991DF() {
    Check::<GenEvalStoredCompletionsDataSourceConfig>(
        r#"{"schema":{"fixture":{"fixture":true}},"type":"stored_completions","metadata":{"fixture":"value"}}"#,
        &["schema", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape1243508E2908D144() {
    Check::<PublicEmptyFileChunkingStrategy>(
        r#"{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape2BF65619CD288F9A() {
    Check::<PublicEmptyFileChunkingStrategyParam>(r#"{"type":"auto"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape23E3DD281ED7297B() {
    Check::<PublicEmptyFileContent>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape2957140A2BE764DC() {
    Check::<GenFileDeleted>(
        r#"{"id":"fixture","deleted":true,"object":"file"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicCommonPublicShape469F3B6B3E5F215F() {
    Check::<GenFileObject>(
        r#"{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}"#,
        &[
            "id",
            "bytes",
            "created_at",
            "filename",
            "object",
            "purpose",
            "status",
        ],
        &[],
        &[],
        &[
            "id",
            "bytes",
            "created_at",
            "filename",
            "object",
            "purpose",
            "status",
        ],
    );
}
#[test]
fn PublicCommonPublicShapeD93DF13318CDAFBF() {
    Check::<PublicEmptyFilePurpose>(r#""assistants""#, &[], &[], &[], &[]);
    Check::<PublicEmptyFilePurpose>(r#""batch""#, &[], &[], &[], &[]);
    Check::<PublicEmptyFilePurpose>(r#""fine-tune""#, &[], &[], &[], &[]);
    Check::<PublicEmptyFilePurpose>(r#""vision""#, &[], &[], &[], &[]);
    Check::<PublicEmptyFilePurpose>(r#""user_data""#, &[], &[], &[], &[]);
    Check::<PublicEmptyFilePurpose>(r#""evals""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShapeDC7E2FC3C1C044E3() {
    Check::<GenSharedFunctionDefinition>(
        r#"{"name":"fixture","description":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true}"#,
        &["name"],
        &[],
        &[],
        &["name"],
    );
}
#[test]
fn PublicCommonPublicShape5DBE2B821E259095() {
    Check::<PublicEmptyFunctionParameters>(r#"{"fixture":{"fixture":true}}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape8D182C6E31055A26() {
    Check::<GenImage>(
        r#"{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShapeF54388A9BD19570D() {
    Check::<GenImageEditCompletedEvent>(
        r#"{"b64_json":"fixture","background":"transparent","created_at":1,"output_format":"png","quality":"low","size":"fixture","type":"image_edit.completed","usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1},"model":"fixture","safety_identifier":"fixture"}"#,
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "quality",
            "size",
            "type",
            "usage",
        ],
        &[],
        &[],
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "quality",
            "size",
            "type",
            "usage",
        ],
    );
}
#[test]
fn PublicCommonPublicShape7C6F417BF1E3BA24() {
    Check::<GenImageEditPartialImageEvent>(
        r#"{"b64_json":"fixture","background":"transparent","created_at":1,"output_format":"png","partial_image_index":1,"quality":"low","size":"fixture","type":"image_edit.partial_image"}"#,
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "partial_image_index",
            "quality",
            "size",
            "type",
        ],
        &[],
        &[],
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "partial_image_index",
            "quality",
            "size",
            "type",
        ],
    );
}
#[test]
fn PublicCommonPublicShapeACA69192A21D41B6() {
    Check::<PublicEmptyImageEditStreamEvent>(
        r#"{"b64_json":"fixture","background":"transparent","created_at":1,"output_format":"png","partial_image_index":1,"quality":"low","size":"fixture","type":"image_edit.partial_image"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape4541D5D7573F5DE4() {
    Check::<GenImageGenCompletedEvent>(
        r#"{"b64_json":"fixture","background":"transparent","created_at":1,"output_format":"png","quality":"low","size":"fixture","type":"image_generation.completed","usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1},"model":"fixture","safety_identifier":"fixture"}"#,
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "quality",
            "size",
            "type",
            "usage",
        ],
        &[],
        &[],
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "quality",
            "size",
            "type",
            "usage",
        ],
    );
}
#[test]
fn PublicCommonPublicShape38C506D7108F345D() {
    Check::<GenImageGenPartialImageEvent>(
        r#"{"b64_json":"fixture","background":"transparent","created_at":1,"output_format":"png","partial_image_index":1,"quality":"low","size":"fixture","type":"image_generation.partial_image"}"#,
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "partial_image_index",
            "quality",
            "size",
            "type",
        ],
        &[],
        &[],
        &[
            "b64_json",
            "background",
            "created_at",
            "output_format",
            "partial_image_index",
            "quality",
            "size",
            "type",
        ],
    );
}
#[test]
fn PublicCommonPublicShapeBC9C8B765B6E09BD() {
    Check::<PublicEmptyImageGenStreamEvent>(
        r#"{"b64_json":"fixture","background":"transparent","created_at":1,"output_format":"png","partial_image_index":1,"quality":"low","size":"fixture","type":"image_generation.partial_image"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape9F2D253C6E9A72FC() {
    Check::<PublicEmptyImageModel>(r#""gpt-image-1.5""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2-2026-04-21""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2.5-sunburst""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2.5-sunburst-2026-09-08""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2.5-flare""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2.5-flare-2026-09-08""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2.6-sunburst""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-2.6-flare""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-1""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""gpt-image-1-mini""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""chatgpt-image-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""dall-e-2""#, &[], &[], &[], &[]);
    Check::<PublicEmptyImageModel>(r#""dall-e-3""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape05024D20CEBAE45B() {
    Check::<GenImagesResponse>(
        r#"{"created":1,"background":"transparent","data":[{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}],"model":"fixture","output_format":"png","quality":"low","safety_identifier":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1},"usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1}}}"#,
        &["created"],
        &[],
        &[],
        &["created"],
    );
}
#[test]
fn PublicCommonPublicShapeB7C3109F36434D33() {
    Check::<PublicEmptyMetadata>(r#"{"fixture":"fixture"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShapeB82366CB30AA8CAD() {
    Check::<GenModel>(
        r#"{"id":"fixture","created":1,"object":"model","owned_by":"fixture","shutdown_date":"fixture"}"#,
        &["id", "created", "object", "owned_by"],
        &[],
        &[],
        &["id", "created", "object", "owned_by"],
    );
}
#[test]
fn PublicCommonPublicShape9DFAFDFE4082E25F() {
    Check::<GenModelDeleted>(
        r#"{"id":"fixture","deleted":true,"object":"fixture"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicCommonPublicShape43E7872EE77DA516() {
    Check::<GenModeration>(
        r#"{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}"#,
        &[
            "categories",
            "category_applied_input_types",
            "category_scores",
            "flagged",
        ],
        &[],
        &[],
        &[
            "categories",
            "category_applied_input_types",
            "category_scores",
            "flagged",
        ],
    );
}
#[test]
fn PublicCommonPublicShape44046360F81CEBA4() {
    Check::<GenModerationCreateResponse>(
        r#"{"id":"fixture","model":"fixture","results":[{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}]}"#,
        &["id", "model", "results"],
        &[],
        &[],
        &["id", "model", "results"],
    );
}
#[test]
fn PublicCommonPublicShapeD06D3F0D63787D05() {
    Check::<GenModerationImageURLInputParam>(
        r#"{"image_url":{"url":"fixture"},"type":"image_url"}"#,
        &["image_url", "type"],
        &[],
        &[],
        &["image_url", "type"],
    );
}
#[test]
fn PublicCommonPublicShape5FEBB9CE732CE349() {
    Check::<PublicEmptyModerationModel>(r#""omni-moderation-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyModerationModel>(r#""omni-moderation-2024-09-26""#, &[], &[], &[], &[]);
    Check::<PublicEmptyModerationModel>(r#""text-moderation-latest""#, &[], &[], &[], &[]);
    Check::<PublicEmptyModerationModel>(r#""text-moderation-stable""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape0A7012F00327D582() {
    Check::<PublicEmptyModerationMultiModalInputParam>(
        r#"{"image_url":{"url":"fixture"},"type":"image_url"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape35800F68B413ABB8() {
    Check::<GenModerationTextInputParam>(
        r#"{"text":"fixture","type":"text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeC35AB63C23C2152E() {
    Check::<PublicEmptyOAuthErrorCode>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape961378B2A975E662() {
    Check::<GenOtherFileChunkingStrategyObject>(
        r#"{"type":"other"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShapeD5FF7866ECCFEE6F() {
    Check::<GenSharedReasoning>(
        r#"{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShapeD15082C05D77ACFA() {
    Check::<PublicEmptyReasoningEffort>(r#""none""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape629518074E882229() {
    Check::<GenSharedResponseFormatJSONObject>(
        r#"{"type":"json_object"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape7C280F66CBCE37BA() {
    Check::<GenSharedResponseFormatJSONSchema>(
        r#"{"json_schema":{"name":"fixture","description":"fixture","schema":{"fixture":{"fixture":true}},"strict":true},"type":"json_schema"}"#,
        &["json_schema", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape3DE032FB094D2B7F() {
    Check::<GenSharedResponseFormatText>(r#"{"type":"text"}"#, &["type"], &[], &[], &["type"]);
}
#[test]
fn PublicCommonPublicShapeC2CB68125BB4ADE1() {
    Check::<GenSharedResponseFormatTextGrammar>(
        r#"{"grammar":"fixture","type":"grammar"}"#,
        &["grammar", "type"],
        &[],
        &[],
        &["grammar", "type"],
    );
}
#[test]
fn PublicCommonPublicShape2937403CAA68585B() {
    Check::<GenSharedResponseFormatTextPython>(
        r#"{"type":"python"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape6C268F73FDF05D6D() {
    Check::<PublicEmptyResponsesModel>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape5DFD4C9DC53C7A5E() {
    Check::<GenSkillList>(
        r#"{"data":[{"id":"fixture","created_at":1,"default_version":"fixture","description":"fixture","latest_version":"fixture","name":"fixture","object":"skill"}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        &["data", "has_more", "object"],
        &[],
        &[],
        &["data", "has_more", "object"],
    );
}
#[test]
fn PublicCommonPublicShape0C502C98D055E17D() {
    Check::<GenStaticFileChunkingStrategy>(
        r#"{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1}"#,
        &["chunk_overlap_tokens", "max_chunk_size_tokens"],
        &[],
        &[],
        &["chunk_overlap_tokens", "max_chunk_size_tokens"],
    );
}
#[test]
fn PublicCommonPublicShape24EB39F863DB6B5C() {
    Check::<GenStaticFileChunkingStrategyObject>(
        r#"{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}"#,
        &["static", "type"],
        &[],
        &[],
        &["static", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeF7D7A58921BA07A1() {
    Check::<GenStaticFileChunkingStrategyObjectParam>(
        r#"{"static":{"chunk_overlap_tokens":1,"max_chunk_size_tokens":1},"type":"static"}"#,
        &["static", "type"],
        &[],
        &[],
        &["static", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeCBA38310168BD812() {
    Check::<GenUpload>(
        r#"{"id":"fixture","bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","object":"upload","purpose":"fixture","status":"pending","file":{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}}"#,
        &[
            "id",
            "bytes",
            "created_at",
            "expires_at",
            "filename",
            "object",
            "purpose",
            "status",
        ],
        &[],
        &[],
        &[
            "id",
            "bytes",
            "created_at",
            "expires_at",
            "filename",
            "object",
            "purpose",
            "status",
        ],
    );
}
#[test]
fn PublicCommonPublicShapeAD49BB308CBACEB4() {
    Check::<GenVectorStore>(
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}"#,
        &[
            "id",
            "created_at",
            "file_counts",
            "name",
            "object",
            "status",
            "usage_bytes",
        ],
        &[],
        &[],
        &[
            "id",
            "created_at",
            "file_counts",
            "name",
            "object",
            "status",
            "usage_bytes",
        ],
    );
}
#[test]
fn PublicCommonPublicShape9DBB32AFF54C34B6() {
    Check::<GenVectorStoreDeleted>(
        r#"{"id":"fixture","deleted":true,"object":"vector_store.deleted"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicCommonPublicShape4EFA77FBAE2A7D13() {
    Check::<GenVectorStoreSearchResponse>(
        r#"{"attributes":{"fixture":"fixture"},"content":[{"text":"fixture","type":"text"}],"file_id":"fixture","filename":"fixture","score":0.5}"#,
        &["content", "file_id", "filename", "score"],
        &[],
        &[],
        &["content", "file_id", "filename", "score"],
    );
}
#[test]
fn PublicCommonPublicShapeFA766C9FFCBDF94E() {
    Check::<PublicEmptyVideoModel>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape1404F05F008C647A() {
    Check::<PublicAudioSpeechModel>(r#""tts-1""#, &[], &[], &[], &[]);
    Check::<PublicAudioSpeechModel>(r#""tts-1-hd""#, &[], &[], &[], &[]);
    Check::<PublicAudioSpeechModel>(r#""gpt-4o-mini-tts""#, &[], &[], &[], &[]);
    Check::<PublicAudioSpeechModel>(r#""gpt-4o-mini-tts-2025-12-15""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShapeBEDA6FF74F47F0DC() {
    Check::<GenAudioTranscription>(
        r#"{"text":"fixture","languages":[{"code":"fixture"}],"logprobs":[{"token":"fixture","bytes":[0.5],"logprob":0.5}],"usage":{"input_tokens":1,"output_tokens":1,"total_tokens":1,"type":"tokens","input_token_details":{"fixture":true}}}"#,
        &["text"],
        &[],
        &[],
        &["text"],
    );
}
#[test]
fn PublicCommonPublicShape59C5787CE715E658() {
    Check::<PublicAudioTranscriptionCreateResponse>(
        r#"{"text":"fixture","languages":[{"code":"fixture"}],"logprobs":[{"token":"fixture","bytes":[0.5],"logprob":0.5}],"usage":{"input_tokens":1,"output_tokens":1,"total_tokens":1,"type":"tokens","input_token_details":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShapeD4CBC0E136F08DAD() {
    Check::<GenAudioTranscriptionDiarized>(
        r#"{"duration":0.5,"segments":[{"fixture":true}],"task":"transcribe","text":"fixture","usage":{"fixture":true}}"#,
        &["duration", "segments", "task", "text"],
        &[],
        &[],
        &["duration", "task", "text"],
    );
}
#[test]
fn PublicCommonPublicShapeBC2B5972F6CA97E3() {
    Check::<GenAudioTranscriptionDiarizedSegment>(
        r#"{"id":"fixture","end":0.5,"speaker":"fixture","start":0.5,"text":"fixture","type":"transcript.text.segment"}"#,
        &["id", "end", "speaker", "start", "text", "type"],
        &[],
        &[],
        &["id", "end", "speaker", "start", "text", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeF859251CDA1856DA() {
    Check::<PublicAudioTranscriptionInclude>(r#""logprobs""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape540DD91EDA4B9D80() {
    Check::<GenAudioTranscriptionLanguage>(r#"{"code":"fixture"}"#, &["code"], &[], &[], &["code"]);
}
#[test]
fn PublicCommonPublicShapeA189A02DCAA3C1E9() {
    Check::<GenAudioTranscriptionSegment>(
        r#"{"id":1,"avg_logprob":0.5,"compression_ratio":0.5,"end":0.5,"no_speech_prob":0.5,"seek":1,"start":0.5,"temperature":0.5,"text":"fixture","tokens":[1]}"#,
        &[
            "id",
            "avg_logprob",
            "compression_ratio",
            "end",
            "no_speech_prob",
            "seek",
            "start",
            "temperature",
            "text",
            "tokens",
        ],
        &[],
        &[],
        &[
            "id",
            "avg_logprob",
            "compression_ratio",
            "end",
            "no_speech_prob",
            "seek",
            "start",
            "temperature",
            "text",
            "tokens",
        ],
    );
}
#[test]
fn PublicCommonPublicShapeB6E2EEC96D52472F() {
    Check::<PublicAudioTranscriptionStreamEvent>(
        r#"{"id":"fixture","end":0.5,"speaker":"fixture","start":0.5,"text":"fixture","type":"transcript.text.segment"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape1A3A66F63DBA8238() {
    Check::<GenAudioTranscriptionTextDeltaEvent>(
        r#"{"delta":"fixture","type":"transcript.text.delta","logprobs":[{"fixture":true}],"segment_id":"fixture"}"#,
        &["delta", "type"],
        &[],
        &[],
        &["delta", "type"],
    );
}
#[test]
fn PublicCommonPublicShape2CDCEDAF55B03EC0() {
    Check::<GenAudioTranscriptionTextDoneEvent>(
        r#"{"text":"fixture","type":"transcript.text.done","languages":[{"fixture":true}],"logprobs":[{"fixture":true}],"usage":{"input_tokens":1,"output_tokens":1,"total_tokens":1,"type":"tokens","input_token_details":{"fixture":true}}}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeC02FA43E3F81EF45() {
    Check::<GenAudioTranscriptionTextSegmentEvent>(
        r#"{"id":"fixture","end":0.5,"speaker":"fixture","start":0.5,"text":"fixture","type":"transcript.text.segment"}"#,
        &["id", "end", "speaker", "start", "text", "type"],
        &[],
        &[],
        &["id", "end", "speaker", "start", "text", "type"],
    );
}
#[test]
fn PublicCommonPublicShape97717076BCF5A891() {
    Check::<GenAudioTranscriptionVerbose>(
        r#"{"duration":0.5,"language":"fixture","text":"fixture","segments":[{"fixture":true}],"usage":{"seconds":0.5,"type":"duration"},"words":[{"fixture":true}]}"#,
        &["duration", "language", "text"],
        &[],
        &[],
        &["duration", "language", "text"],
    );
}
#[test]
fn PublicCommonPublicShapeDD3E0B115752046E() {
    Check::<GenAudioTranscriptionWord>(
        r#"{"end":0.5,"start":0.5,"word":"fixture"}"#,
        &["end", "start", "word"],
        &[],
        &[],
        &["end", "start", "word"],
    );
}
#[test]
fn PublicCommonPublicShape413E96B976F891F8() {
    Check::<GenAudioTranslation>(r#"{"text":"fixture"}"#, &["text"], &[], &[], &["text"]);
}
#[test]
fn PublicCommonPublicShapeE5648A24D8446D53() {
    Check::<PublicAudioTranslationCreateResponse>(r#"{"text":"fixture"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape35862BCBC93AE7BB() {
    Check::<GenAudioTranslationVerbose>(
        r#"{"duration":0.5,"language":"fixture","text":"fixture","segments":[{"fixture":true}]}"#,
        &["duration", "language", "text"],
        &[],
        &[],
        &["duration", "language", "text"],
    );
}
#[test]
fn PublicCommonPublicShape1D0E1D17157152C2() {
    Check::<GenAudioVoice>(
        r#"{"id":"fixture","created_at":1,"name":"fixture","object":"audio.voice","type":"audio_sample","prompt":"fixture"}"#,
        &["id", "created_at", "name", "object", "type"],
        &[],
        &[],
        &["id", "created_at", "name", "object", "type"],
    );
}
#[test]
fn PublicCommonPublicShape7E4C5222675017FB() {
    Check::<GenAudioVoiceConsent>(
        r#"{"id":"fixture","created_at":1,"language":"fixture","name":"fixture","object":"audio.voice_consent"}"#,
        &["id", "created_at", "language", "name", "object"],
        &[],
        &[],
        &["id", "created_at", "language", "name", "object"],
    );
}
#[test]
fn PublicCommonPublicShape452285B36DF28032() {
    Check::<GenAudioVoiceConsentDeleted>(
        r#"{"id":"fixture","deleted":true,"object":"audio.voice_consent"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicCommonPublicShapeF7A0655769EF24B7() {
    Check::<GenAudioVoiceDeleted>(
        r#"{"id":"fixture","deleted":true,"object":"audio.voice.deleted"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicCommonPublicShapeB9FAF2AB3C8EC732() {
    Check::<GenChatChatCompletion>(
        r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#,
        &["id", "choices", "created", "model", "object"],
        &[],
        &[],
        &["id", "created", "model", "object"],
    );
}
#[test]
fn PublicCommonPublicShapeB7863C0751C33E31() {
    Check::<GenChatChatCompletionAllowedToolChoiceParam>(
        r#"{"allowed_tools":{"mode":"auto","tools":[{"fixture":{"fixture":true}}]},"type":"allowed_tools"}"#,
        &["allowed_tools", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape5E9B8E59F96D11C8() {
    Check::<GenChatChatCompletionAllowedToolsParam>(
        r#"{"mode":"auto","tools":[{"fixture":{"fixture":true}}]}"#,
        &["mode", "tools"],
        &[],
        &[],
        &["mode"],
    );
}
#[test]
fn PublicCommonPublicShape461C56AA8FC1D6DA() {
    Check::<GenChatChatCompletionAssistantMessageParam>(
        r#"{"role":"assistant","audio":{"id":"fixture"},"content":"fixture","function_call":{"arguments":"fixture","name":"fixture"},"name":"fixture","refusal":"fixture","tool_calls":[{"fixture":true}]}"#,
        &["role"],
        &[],
        &["name", "tool_calls"],
        &["role"],
    );
}
#[test]
fn PublicCommonPublicShapeC62F14576B183181() {
    Check::<GenChatChatCompletionAudio>(
        r#"{"id":"fixture","data":"fixture","expires_at":1,"transcript":"fixture"}"#,
        &["id", "data", "expires_at", "transcript"],
        &[],
        &[],
        &["id", "data", "expires_at", "transcript"],
    );
}
#[test]
fn PublicCommonPublicShape69F216FE58916972() {
    Check::<GenChatChatCompletionAudioParam>(
        r#"{"format":"wav","voice":"fixture"}"#,
        &["format", "voice"],
        &[],
        &[],
        &["format"],
    );
}
#[test]
fn PublicCommonPublicShape8EB909A36508A146() {
    Check::<GenChatChatCompletionChunk>(
        r#"{"id":"fixture","choices":[{"delta":{"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"developer","tool_calls":[{"fixture":true}]},"index":1,"finish_reason":"stop","logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion.chunk","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"obfuscation":"fixture","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#,
        &["id", "choices", "created", "model", "object"],
        &[],
        &[],
        &["id", "created", "model", "object"],
    );
}
#[test]
fn PublicCommonPublicShape5F1CB5CC2EBA1458() {
    Check::<GenChatChatCompletionContentPartImage>(
        r#"{"image_url":{"url":"fixture","detail":"auto"},"type":"image_url","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["image_url", "type"],
        &[],
        &[],
        &["image_url", "type"],
    );
}
#[test]
fn PublicCommonPublicShape76EE5413B7FC5DF2() {
    Check::<GenChatChatCompletionContentPartInputAudioParam>(
        r#"{"input_audio":{"data":"fixture","format":"wav"},"type":"input_audio","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["input_audio", "type"],
        &[],
        &["prompt_cache_breakpoint"],
        &["input_audio", "type"],
    );
}
#[test]
fn PublicCommonPublicShape2C09D5EB74B9A144() {
    Check::<PublicChatChatCompletionContentPartParam>(
        r#"{"text":"fixture","type":"text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape9D3A3EB4DE445CA3() {
    Check::<GenChatChatCompletionContentPartRefusalParam>(
        r#"{"refusal":"fixture","type":"refusal"}"#,
        &["refusal", "type"],
        &[],
        &[],
        &["refusal", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeDC72862666303DFC() {
    Check::<GenChatChatCompletionContentPartText>(
        r#"{"text":"fixture","type":"text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicCommonPublicShape3BC722F69E5921C6() {
    Check::<GenChatChatCompletionCustomToolParam>(
        r#"{"custom":{"name":"fixture","description":"fixture","format":{"fixture":true}},"type":"custom"}"#,
        &["custom", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShape9F4CE1D184027FD1() {
    Check::<GenChatChatCompletionDeleted>(
        r#"{"id":"fixture","deleted":true,"object":"chat.completion.deleted"}"#,
        &["id", "deleted", "object"],
        &[],
        &[],
        &["id", "deleted", "object"],
    );
}
#[test]
fn PublicCommonPublicShapeB70019DD7BD5285B() {
    Check::<GenChatChatCompletionDeveloperMessageParam>(
        r#"{"content":"fixture","role":"developer","name":"fixture"}"#,
        &["content", "role"],
        &[],
        &["name"],
        &["role"],
    );
}
#[test]
fn PublicCommonPublicShape6B699B3F8C14D2E4() {
    Check::<GenChatChatCompletionFunctionCallOptionParam>(
        r#"{"name":"fixture"}"#,
        &["name"],
        &[],
        &[],
        &["name"],
    );
}
#[test]
fn PublicCommonPublicShapeF582EB6C4419BE66() {
    Check::<GenChatChatCompletionFunctionMessageParam>(
        r#"{"content":"fixture","name":"fixture","role":"function"}"#,
        &["content", "name", "role"],
        &["content"],
        &[],
        &["name", "role"],
    );
}
#[test]
fn PublicCommonPublicShapeC1DC77520076D80D() {
    Check::<GenChatChatCompletionFunctionTool>(
        r#"{"function":{"name":"fixture","description":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true},"type":"function"}"#,
        &["function", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShapeB98127CCAD637E2C() {
    Check::<GenChatChatCompletionMessage>(
        r#"{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}"#,
        &["role"],
        &[],
        &[],
        &["role"],
    );
}
#[test]
fn PublicCommonPublicShape0516164C65F343E9() {
    Check::<GenChatChatCompletionMessageCustomToolCall>(
        r#"{"id":"fixture","custom":{"input":"fixture","name":"fixture"},"type":"custom"}"#,
        &["id", "custom", "type"],
        &[],
        &[],
        &["id", "custom", "type"],
    );
}
#[test]
fn PublicCommonPublicShape0D63B956C9D238E9() {
    Check::<GenChatChatCompletionMessageFunctionToolCall>(
        r#"{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}"#,
        &["id", "function", "type"],
        &[],
        &[],
        &["id", "function", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeDE28D1CD0606D33C() {
    Check::<PublicChatChatCompletionMessageParam>(
        r#"{"content":"fixture","role":"developer","name":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShapeE7F101E42F2F496A() {
    Check::<PublicChatChatCompletionMessageToolCallUnion>(
        r#"{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape42C5761B591C3E7D() {
    Check::<PublicChatChatCompletionModality>(r#""text""#, &[], &[], &[], &[]);
    Check::<PublicChatChatCompletionModality>(r#""audio""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape37096A98E89AEED9() {
    Check::<GenChatChatCompletionNamedToolChoiceCustomParam>(
        r#"{"custom":{"name":"fixture"},"type":"custom"}"#,
        &["custom", "type"],
        &[],
        &[],
        &["custom", "type"],
    );
}
#[test]
fn PublicCommonPublicShape8929DDCE93B0CBDC() {
    Check::<GenChatChatCompletionNamedToolChoiceParam>(
        r#"{"function":{"name":"fixture"},"type":"function"}"#,
        &["function", "type"],
        &[],
        &[],
        &["function", "type"],
    );
}
#[test]
fn PublicCommonPublicShape17C4700878FCAD32() {
    Check::<GenChatChatCompletionPredictionContentParam>(
        r#"{"content":"fixture","type":"content"}"#,
        &["content", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicCommonPublicShapeD3B923EBBF452F78() {
    Check::<PublicChatChatCompletionReasoningEffort>(r#""none""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape99CAACA009D294F4() {
    Check::<PublicChatChatCompletionRole>(r#""developer""#, &[], &[], &[], &[]);
    Check::<PublicChatChatCompletionRole>(r#""system""#, &[], &[], &[], &[]);
    Check::<PublicChatChatCompletionRole>(r#""user""#, &[], &[], &[], &[]);
    Check::<PublicChatChatCompletionRole>(r#""assistant""#, &[], &[], &[], &[]);
    Check::<PublicChatChatCompletionRole>(r#""tool""#, &[], &[], &[], &[]);
    Check::<PublicChatChatCompletionRole>(r#""function""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape41285B4855B5F738() {
    Check::<GenChatChatCompletionStoreMessage>(
        r#"{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"type":"url_citation","url_citation":{"end_index":1,"start_index":1,"title":"fixture","url":"fixture"}}],"audio":{"id":"fixture","data":"fixture","expires_at":1,"transcript":"fixture"},"function_call":{"arguments":"fixture","name":"fixture"},"tool_calls":[{"fixture":true}],"id":"fixture","content_parts":[{"fixture":true}]}"#,
        &["role", "id"],
        &[],
        &[],
        &["role", "id"],
    );
}
#[test]
fn PublicCommonPublicShapeE3833A38B3B3A5EC() {
    Check::<GenChatChatCompletionSystemMessageParam>(
        r#"{"content":"fixture","role":"system","name":"fixture"}"#,
        &["content", "role"],
        &[],
        &["name"],
        &["role"],
    );
}
#[test]
fn PublicCommonPublicShape76166E2736C9940B() {
    Check::<GenChatChatCompletionTokenLogprob>(
        r#"{"token":"fixture","bytes":[1],"logprob":0.5,"top_logprobs":[{"token":"fixture","bytes":[1],"logprob":0.5}]}"#,
        &["token", "logprob", "top_logprobs"],
        &[],
        &[],
        &["token", "logprob", "top_logprobs"],
    );
}
#[test]
fn PublicCommonPublicShape9C5DDA6021A4EA9C() {
    Check::<PublicChatChatCompletionToolChoiceOptionParam>(r#""none""#, &[], &[], &[], &[]);
}
#[test]
fn PublicCommonPublicShape4909D2FAA2A004A8() {
    Check::<GenChatChatCompletionToolMessageParam>(
        r#"{"content":"fixture","role":"tool","tool_call_id":"fixture"}"#,
        &["content", "role", "tool_call_id"],
        &[],
        &[],
        &["role", "tool_call_id"],
    );
}
#[test]
fn PublicCommonPublicShape62E6EB1952055DDF() {
    Check::<PublicChatChatCompletionToolUnionParam>(
        r#"{"function":{"name":"fixture","description":"fixture","parameters":{"fixture":true},"strict":true},"type":"function"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShapeCFFD3D183772B4FD() {
    Check::<GenChatChatCompletionUserMessageParam>(
        r#"{"content":"fixture","role":"user","name":"fixture"}"#,
        &["content", "role"],
        &[],
        &["name"],
        &["role"],
    );
}
#[test]
fn PublicCommonPublicShape8D4A88A30D00D864() {
    Check::<GenConversationsComputerScreenshotContent>(
        r#"{"detail":"low","file_id":"fixture","image_url":"fixture","type":"computer_screenshot","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &["detail", "type"],
        &[],
        &[],
        &["detail", "type"],
    );
}
#[test]
fn PublicCommonPublicShape7206933D2A762202() {
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"content":{"fixture":true},"role":"user","phase":"commentary","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"content":[{"fixture":true}],"role":"user","status":"in_progress","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"fixture":true},"actions":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"type":"computer_call_output","id":"fixture","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","action":{"fixture":true},"status":"in_progress","type":"web_search_call","results":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"output":{"fixture":true},"type":"function_call_output","id":"fixture","call_id":"fixture","caller":{"fixture":true},"name":"fixture","namespace":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"arguments":{"fixture":true},"type":"tool_search_call","id":"fixture","call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"tools":[{"fixture":true}],"type":"tool_search_output","id":"fixture","call_id":"fixture","execution":"server","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"role":"developer","tools":[{"fixture":true}],"type":"additional_tools","id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","summary":[{"text":"fixture","type":"summary_text"}],"type":"reasoning","content":[{"text":"fixture","type":"reasoning_text"}],"encrypted_content":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"encrypted_content":"fixture","type":"compaction","id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","result":"fixture","status":"in_progress","type":"image_generation_call","action":"generate","background":"transparent","error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","moderation_details":{"categories":["fixture"],"moderation_stage":"input"}},"output_format":"png","quality":"low","revised_prompt":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","action":{"command":["fixture"],"env":{"fixture":"fixture"},"type":"exec","timeout_ms":1,"user":"fixture","working_directory":"fixture"},"call_id":"fixture","status":"in_progress","type":"local_shell_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","output":"fixture","type":"local_shell_call_output","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","type":"shell_call","id":"fixture","caller":{"fixture":true},"environment":{"fixture":true},"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"call_id":"fixture","output":[{"outcome":{"fixture":true},"stderr":"fixture","stdout":"fixture"}],"type":"shell_call_output","id":"fixture","caller":{"fixture":true},"max_output_length":1,"status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"call_id":"fixture","operation":{"fixture":true},"status":"in_progress","type":"apply_patch_call","id":"fixture","caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"call_id":"fixture","status":"completed","type":"apply_patch_call_output","id":"fixture","caller":{"fixture":true},"output":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","server_label":"fixture","tools":[{"input_schema":{"fixture":true},"name":"fixture","annotations":{"fixture":true},"description":"fixture"}],"type":"mcp_list_tools","error":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_approval_request"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"approval_request_id":"fixture","approve":true,"type":"mcp_approval_response","id":"fixture","reason":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_call","approval_request_id":"fixture","error":{"fixture":true},"output":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"type":"compaction_trigger","id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","type":"item_reference"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","code":"fixture","fingerprint":"fixture","type":"program"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationInputItemParam>(
        r#"{"id":"fixture","call_id":"fixture","result":"fixture","status":"completed","type":"program_output"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape0B609F56DCD40EAF() {
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"unknown","status":"in_progress","type":"message","phase":"commentary"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","async":true,"caller":{"fixture":true},"namespace":"fixture","status":"in_progress","created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","output":"fixture","status":"in_progress","type":"function_call_output","call_id":"fixture","caller":{"fixture":true},"created_by":"fixture","name":"fixture","namespace":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","queries":["fixture"],"status":"in_progress","type":"file_search_call","results":[{"attributes":{"fixture":{"fixture":true}},"file_id":"fixture","filename":"fixture","score":0.5,"text":"fixture"}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","action":{"fixture":true},"status":"in_progress","type":"web_search_call","results":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","result":"fixture","status":"in_progress","type":"image_generation_call","action":"generate","background":"transparent","error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","moderation_details":{"categories":["fixture"],"moderation_stage":"input"}},"output_format":"png","quality":"low","revised_prompt":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","pending_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"status":"in_progress","type":"computer_call","action":{"fixture":true},"actions":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","output":{"type":"computer_screenshot","file_id":"fixture","image_url":"fixture"},"status":"completed","type":"computer_call_output","acknowledged_safety_checks":[{"id":"fixture","code":"fixture","message":"fixture"}],"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","arguments":{"fixture":true},"call_id":"fixture","execution":"server","status":"in_progress","type":"tool_search_call","created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","execution":"server","status":"in_progress","tools":[{"fixture":true}],"type":"tool_search_output","created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","role":"unknown","tools":[{"fixture":true}],"type":"additional_tools"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","type":"configuration_update","reasoning":{"effort":{"fixture":true},"experimental":{"persistent":{"fixture":true}}},"text":{"format":{"fixture":true}},"tools":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","summary":[{"text":"fixture","type":"summary_text"}],"type":"reasoning","content":[{"text":"fixture","type":"reasoning_text"}],"encrypted_content":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","code":"fixture","fingerprint":"fixture","type":"program"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","result":"fixture","status":"completed","type":"program_output"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","encrypted_content":"fixture","type":"compaction","created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","code":"fixture","container_id":"fixture","outputs":[{"fixture":true}],"status":"in_progress","type":"code_interpreter_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","action":{"command":["fixture"],"env":{"fixture":"fixture"},"type":"exec","timeout_ms":1,"user":"fixture","working_directory":"fixture"},"call_id":"fixture","status":"in_progress","type":"local_shell_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","output":"fixture","type":"local_shell_call_output","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","action":{"commands":["fixture"],"max_output_length":1,"timeout_ms":1},"call_id":"fixture","environment":{"fixture":true},"status":"in_progress","type":"shell_call","caller":{"fixture":true},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","max_output_length":1,"output":[{"outcome":{"fixture":true},"stderr":"fixture","stdout":"fixture","created_by":"fixture"}],"status":"in_progress","type":"shell_call_output","caller":{"fixture":true},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","operation":{"fixture":true},"status":"in_progress","type":"apply_patch_call","caller":{"fixture":true},"created_by":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","call_id":"fixture","status":"completed","type":"apply_patch_call_output","caller":{"fixture":true},"created_by":"fixture","output":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","server_label":"fixture","tools":[{"input_schema":{"fixture":true},"name":"fixture","annotations":{"fixture":true},"description":"fixture"}],"type":"mcp_list_tools","error":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_approval_request"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","approval_request_id":"fixture","approve":true,"type":"mcp_approval_response","reason":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"id":"fixture","arguments":"fixture","name":"fixture","server_label":"fixture","type":"mcp_call","approval_request_id":"fixture","error":{"fixture":true},"output":"fixture","status":"in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","async":true,"caller":{"fixture":true},"namespace":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicConversationsConversationItem>(
        r#"{"call_id":"fixture","output":"fixture","type":"custom_tool_call_output","id":"fixture","caller":{"fixture":true}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape9575C519C9BA1374() {
    Check::<PublicConversationsInputFileContent>(
        r#"{"type":"input_file","detail":"auto","file_data":"fixture","file_id":"fixture","file_url":"fixture","filename":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape8C801C14BC3E8910() {
    Check::<PublicConversationsInputImageContent>(
        r#"{"detail":"low","type":"input_image","file_id":"fixture","image_url":"fixture","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape673861952FE6B6BB() {
    Check::<PublicConversationsInputTextContent>(
        r#"{"text":"fixture","type":"input_text","prompt_cache_breakpoint":{"mode":"explicit","ttl":"30m"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShapeF90F4FEDFD7A4A55() {
    Check::<GenConversationsMessage>(
        r#"{"id":"fixture","content":[{"fixture":true}],"role":"unknown","status":"in_progress","type":"message","phase":"commentary"}"#,
        &["id", "content", "role", "status", "type"],
        &[],
        &[],
        &["id", "role", "status", "type"],
    );
}
#[test]
fn PublicCommonPublicShapeEAB70947F053779E() {
    Check::<PublicConversationsOutputTextContent>(
        r#"{"annotations":[{"fixture":true}],"text":"fixture","type":"output_text","logprobs":[{"token":"fixture","bytes":[1],"logprob":0.5,"top_logprobs":[{"fixture":true}]}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape1407A8AE3F898EF5() {
    Check::<PublicConversationsRefusalContent>(
        r#"{"refusal":"fixture","type":"refusal"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicCommonPublicShape7200CB9C6F99D196() {
    Check::<GenConversationsSummaryTextContent>(
        r#"{"text":"fixture","type":"summary_text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicCommonPublicShape2228F8ED117345E9() {
    Check::<GenConversationsTextContent>(
        r#"{"text":"fixture","type":"text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicCommonPublicShape0B1A86251EB90AC9() {
    Check::<GenSkillsSkillVersionList>(
        r#"{"data":[{"id":"fixture","created_at":1,"description":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"fixture"}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        &["data", "has_more", "object"],
        &[],
        &[],
        &["data", "has_more", "object"],
    );
}
#[test]
fn PublicCommonPublicShapeECA62BCB285E1E41() {
    Check::<GenUploadsUploadPart>(
        r#"{"id":"fixture","created_at":1,"object":"upload.part","upload_id":"fixture"}"#,
        &["id", "created_at", "object", "upload_id"],
        &[],
        &[],
        &["id", "created_at", "object", "upload_id"],
    );
}
