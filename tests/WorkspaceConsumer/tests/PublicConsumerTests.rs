use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
#[allow(dead_code)]
#[path = "../../IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
fn Contains(actual: &Value, expected: &Value) -> bool {
    match expected {
        Value::Object(values) => actual.as_object().is_some_and(|v| {
            values
                .iter()
                .all(|(k, e)| v.get(k).is_some_and(|a| Contains(a, e)))
        }),
        Value::Array(values) => actual.as_array().is_some_and(|v| {
            v.len() == values.len() && v.iter().zip(values).all(|(a, e)| Contains(a, e))
        }),
        _ => actual == expected,
    }
}
fn Check<T: Serialize + DeserializeOwned>(sample: &str) -> TestResult {
    let raw: Value = serde_json::from_str(sample)?;
    let actual: T = serde_json::from_value(raw.clone())?;
    assert!(Contains(&serde_json::to_value(actual)?, &raw));
    Ok(())
}
#[test]
fn CommonPublicPublicModule() -> TestResult {
    Check::<openai::CommonPublicTypes::GenAutoFileChunkingStrategyParam>(r#"{"type":"auto"}"#)
}
#[test]
fn DataPublic1PublicModule() -> TestResult {
    Check::<openai::DataPublic1Types::GenAdminOrganizationAwsExternalStorageProvider>(
        r#"{"account_id":"fixture","bucket":"fixture","external_id":"fixture","region":"fixture","role_arn":"fixture","type":"aws"}"#,
    )
}
#[test]
fn LivePublic1PublicModule() -> TestResult {
    Check::<openai::LivePublic1Types::GenLiveClientConfig>(
        r#"{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}}"#,
    )
}
#[test]
fn RealtimePublic1PublicModule() -> TestResult {
    Check::<openai::RealtimePublic1Types::GenRealtimeAudioTranscription>(
        r#"{"delay":"minimal","keywords":["fixture"],"language":"fixture","languages":["fixture"],"model":"fixture","prompt":"fixture"}"#,
    )
}
#[test]
fn RealtimePublic2PublicModule() -> TestResult {
    Check::<openai::RealtimePublic2Types::GenRealtimeResponseDoneEvent>(
        r#"{"event_id":"fixture","response":{"audio":{"output":{"format":{"fixture":true},"voice":"fixture"}},"conversation_id":"fixture","id":"fixture","max_output_tokens":1,"metadata":{"fixture":"value"},"object":"realtime.response","output":[{"fixture":true}],"output_modalities":["text"],"status":"completed","status_details":{"error":{"code":"fixture","message":"fixture","type":"fixture"},"reason":"turn_detected","type":"completed"},"usage":{"input_token_details":{"audio_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"image_tokens":1,"text_tokens":1},"input_tokens":1,"output_token_details":{"audio_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1}},"type":"response.done"}"#,
    )
}
#[test]
fn ResponsePublic1PublicModule() -> TestResult {
    Check::<openai::ResponsePublic1Types::GenResponsesApplyPatchTool>(
        r#"{"allowed_callers":["direct"],"type":"apply_patch"}"#,
    )
}
#[test]
fn ResponsePublic2PublicModule() -> TestResult {
    Check::<openai::ResponsePublic2Types::GenResponsesResponseFunctionToolCallItem>(
        r#"{"arguments":"fixture","async":true,"call_id":"fixture","caller":{"type":"direct"},"created_by":"fixture","id":"fixture","name":"fixture","namespace":"fixture","status":"in_progress","type":"function_call"}"#,
    )
}
#[test]
fn ResponsePublic3PublicModule() -> TestResult {
    Check::<openai::ResponsePublic3Types::GenResponsesResponseVideoReadTool>(
        r#"{"execution":"client","type":"video_read"}"#,
    )
}
#[test]
fn OptionalSharedTypeIdentity() -> TestResult {
    let raw: Value = serde_json::from_str(
        r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
    )?;
    let model: openai::CommonPublicTypes::GenBatch = serde_json::from_value(raw.clone())?;
    let field: openai::Models::Optional<_> = model.cancelledAt;
    assert!(Contains(
        &serde_json::to_value(field)?,
        &raw["cancelled_at"]
    ));
    Ok(())
}
#[test]
fn OmittableSharedTypeIdentity() -> TestResult {
    let raw: Value =
        serde_json::from_str(r#"{"content":"fixture","role":"user","type":"message"}"#)?;
    let model: openai::CommonPublicTypes::GenDecisionInputMessageParam =
        serde_json::from_value(raw.clone())?;
    let field: openai::Omittable<_> = model.wireType;
    assert!(Contains(&serde_json::to_value(field)?, &raw["type"]));
    Ok(())
}
#[test]
fn RequiredNullableSharedTypeIdentity() -> TestResult {
    let raw: Value =
        serde_json::from_str(r#"{"content":"fixture","name":"fixture","role":"function"}"#)?;
    let model: openai::CommonPublicTypes::GenChatChatCompletionFunctionMessageParam =
        serde_json::from_value(raw.clone())?;
    let field: openai::RequiredNullable<_> = model.content;
    assert!(Contains(&serde_json::to_value(field)?, &raw["content"]));
    Ok(())
}
#[tokio::test]
async fn StrictPublicModelDecodesRealPreparedRoute() -> TestResult {
    use openai::{
        CommonPublicTypes::PublicConversationsConversationItem,
        IndexedResources::GenConversationsItemsRetrieveRequest,
    };
    let raw = json!({"id":"prog_fixture","call_id":"call_fixture","code":"return 42","fingerprint":"fp_fixture","type":"program"});
    let mock = Mock::New(&raw.to_string())?;
    let client = mock.Client()?;
    let params: GenConversationsItemsRetrieveRequest =
        serde_json::from_value(json!({"include":["file_search_call.results"]}))?;
    let prepared = client
        .Conversations()
        .Items()
        .PrepareRetrieve("conv_fixture", "item_fixture", &params)?
        .DecodeAs::<PublicConversationsConversationItem>();
    let result = prepared.Send(&client).await?;
    assert_eq!(serde_json::to_value(result)?["code"], "return 42");
    let record = mock.Finish()?;
    assert_eq!(record.method, "GET");
    let url = reqwest::Url::parse(&format!("http://fixture{}", record.target))?;
    assert_eq!(
        url.path(),
        "/v1/conversations/conv_fixture/items/item_fixture"
    );
    assert_eq!(
        url.query_pairs()
            .find(|(k, _)| k == "include")
            .map(|(_, v)| v.into_owned())
            .as_deref(),
        Some("file_search_call.results")
    );
    Ok(())
}

#[test]
fn BetaPublic1PublicModule() -> TestResult {
    Check::<openai::BetaPublic1Types::GenBetaAgentBrowserAuthenticationCancelParam>(
        r#"{"action":"cancel","type":"browser_authentication"}"#,
    )
}

#[test]
fn BetaPublic4PublicModule() -> TestResult {
    Check::<openai::BetaPublic4Types::GenBetaHostedEnvironmentFileID>(
        r#"{"file_id":"fixture","id":"fixture","path":"fixture","size_bytes":1,"type":"file_id"}"#,
    )
}

#[test]
fn BetaPublic2PublicModule() -> TestResult {
    Check::<openai::BetaPublic2Types::GenBetaBetaNamespaceToolReference>(
        r#"{"name":"fixture","type":"namespace"}"#,
    )
}

#[test]
fn BetaPublic3PublicModule() -> TestResult {
    Check::<openai::BetaPublic3Types::GenBetaBetaResponseMcpCallArgumentsDoneEvent>(
        r#"{"agent":{"agent_name":"fixture"},"arguments":"fixture","item_id":"fixture","output_index":1,"sequence_number":1,"type":"response.mcp_call_arguments.done"}"#,
    )
}
