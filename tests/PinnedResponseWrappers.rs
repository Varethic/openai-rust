#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{CheckDecoded, CheckPinnedWire, Mock, TestResult};
use openai::WireContract::{ValidateRawRouteResponse, WireValidation, WireValidationLimits};
use openai::{IndexedResources as Indexed, StrictStableResources as StrictStable};
#[tokio::test]
async fn PinnedResponseWrapperBetaCreate() -> TestResult {
    let response = r#"{"id":"fixture","created_at":0.5,"model":"gpt-6-astra","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: Indexed::GenBetaResponsesCreateRequest = serde_json::from_str(
        r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
    )?;
    let plan = client.Beta().Responses().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaResponse>(
        "client.beta.responses.create",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<Indexed::GenBetaBetaResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperBetaCancel() -> TestResult {
    let response = r#"{"id":"fixture","created_at":0.5,"model":"gpt-6-astra","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: Indexed::GenBetaResponsesCancelRequest = serde_json::from_str(r#"{}"#)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareCancel("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaResponse>(
        "client.beta.responses.cancel",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<Indexed::GenBetaBetaResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperBetaDelete() -> TestResult {
    let response = "";
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: Indexed::GenBetaResponsesDeleteRequest = serde_json::from_str(r#"{}"#)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareDelete("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    assert_eq!(raw.status.as_u16(), 204);
    assert!(raw.Body().is_empty());
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 204);
    body.ReadJson::<()>(1024 * 1024).await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperBetaRetrieve() -> TestResult {
    let response = r#"{"id":"fixture","created_at":0.5,"model":"gpt-6-astra","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: Indexed::GenBetaResponsesRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareRetrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaResponse>(
        "client.beta.responses.retrieve",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<Indexed::GenBetaBetaResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperBetaCompact() -> TestResult {
    let response = r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","agent":{"agent_name":"fixture"},"phase":"commentary"}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: Indexed::GenBetaResponsesCompactRequest =
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?;
    let plan = client.Beta().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaCompactedResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<Indexed::GenBetaBetaCompactedResponse>(
        "client.beta.responses.compact",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<Indexed::GenBetaBetaCompactedResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperStableDelete() -> TestResult {
    let response = "";
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .Responses()
        .PrepareDelete("resp_677efb5139a88190b512bc3fef8e535d")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    assert_eq!(raw.status.as_u16(), 204);
    assert!(raw.Body().is_empty());
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 204);
    body.ReadJson::<()>(1024 * 1024).await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperStableCreate() -> TestResult {
    let response = r#"{"id":"fixture","created_at":0.5,"model":"fixture","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: StrictStable::GenResponsesCreateRequest = serde_json::from_str(
        r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
    )?;
    let plan = client.StrictStable().Responses().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<StrictStable::GenResponsesResponse>(
        "client.responses.create",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<StrictStable::GenResponsesResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"input":"Write a one-sentence bedtime story about a unicorn.","model":"gpt-6.2-sol"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperStableCancel() -> TestResult {
    let response = r#"{"id":"fixture","created_at":0.5,"model":"fixture","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .Responses()
        .PrepareCancel("resp_677efb5139a88190b512bc3fef8e535d")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<StrictStable::GenResponsesResponse>(
        "client.responses.cancel",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<StrictStable::GenResponsesResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperStableCompact() -> TestResult {
    let response = r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: StrictStable::GenResponsesCompactRequest =
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?;
    let plan = client.StrictStable().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesCompactedResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<StrictStable::GenResponsesCompactedResponse>(
        "client.responses.compact",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<StrictStable::GenResponsesCompactedResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedResponseWrapperStableRetrieve() -> TestResult {
    let response = r#"{"id":"fixture","created_at":0.5,"model":"fixture","object":"response","output":[{"id":"fixture","content":[{"annotations":[],"text":"fixture","type":"output_text"}],"role":"assistant","status":"in_progress","type":"message","phase":"commentary"}],"parallel_tool_calls":true,"tool_choice":"none","tools":[{"name":"fixture","type":"function","parameters":{"fixture":{"fixture":true}},"strict":true,"allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}],"access_programs":{"cyber":"standard"},"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"temperature":0.5,"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"},"output":{"categories":{"fixture":true},"category_applied_input_types":{"fixture":[]},"category_scores":{"fixture":0.5},"flagged":true,"model":"fixture","type":"moderation_result"}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":"fixture"},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"type":"text"},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#;
    let config = openai::Config::New("fixture")?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let params: StrictStable::GenResponsesRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    let plan = client
        .StrictStable()
        .Responses()
        .PrepareRetrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.RequestId().as_deref(), Some("fixture"));
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesResponse = raw.Parse()?;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    assert_eq!(raw.status.as_u16(), 200);
    CheckDecoded(serde_json::to_value(decoded)?, expected.clone())?;
    let validated = ValidateRawRouteResponse::<StrictStable::GenResponsesResponse>(
        "client.responses.retrieve",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    CheckDecoded(serde_json::to_value(validated.value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    assert_eq!(body.RequestId().as_deref(), Some("fixture"));
    assert_eq!(body.Status().as_u16(), 200);
    let decoded = body
        .ReadJson::<StrictStable::GenResponsesResponse>(1024 * 1024)
        .await?;
    assert_eq!(body.BytesRead(), response.len());
    assert!(body.IsClosed());
    CheckDecoded(serde_json::to_value(decoded)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
