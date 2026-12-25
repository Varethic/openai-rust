// Generated native loopback route/request/response tests.
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::IndexedResources::*;
use serde_json::Value;

#[path = "IndexedSupport/Streams.rs"]
mod Streams;
#[tokio::test]
async fn PinnedBetaResponsesCancelRoute() -> TestResult {
    let params: GenBetaResponsesCancelRequest =
        serde_json::from_str(r#"{"openai-beta":["responses_multi_agent=v1"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Responses()
        .Cancel("fixture-response_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/fixture-response_id%2F%2B/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Responses()
        .PrepareCancel("fixture-response_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/fixture-response_id%2F%2B/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/fixture-response_id%2F%2B/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaResponsesCompactRoute() -> TestResult {
    let params: GenBetaResponsesCompactRequest = serde_json::from_str(
        r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}],"openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"fixture":true}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Responses().Compact(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"fixture":true}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Responses().PrepareCompact(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaResponsesCreateRoute() -> TestResult {
    let params: GenBetaResponsesCreateRequest = serde_json::from_str(
        r#"{"model":"fixture","service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":{"fixture":true},"image":{"context_compression":"auto"},"include":[{"fixture":true}],"input":{"fixture":true},"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"moderation":{"model":"fixture","policy":{"input":{"fixture":true},"output":{"fixture":true}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture","openai-beta":["responses_multi_agent=v1"],"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Beta().Responses().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":{"fixture":true},"image":{"context_compression":"auto"},"include":[{"fixture":true}],"input":{"fixture":true},"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"moderation":{"model":"fixture","policy":{"input":{"fixture":true},"output":{"fixture":true}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Beta().Responses().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":{"fixture":true},"image":{"context_compression":"auto"},"include":[{"fixture":true}],"input":{"fixture":true},"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"moderation":{"model":"fixture","policy":{"input":{"fixture":true},"output":{"fixture":true}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":{"fixture":true},"image":{"context_compression":"auto"},"include":[{"fixture":true}],"input":{"fixture":true},"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"moderation":{"model":"fixture","policy":{"input":{"fixture":true},"output":{"fixture":true}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaResponsesDeleteRoute() -> TestResult {
    let params: GenBetaResponsesDeleteRequest =
        serde_json::from_str(r#"{"openai-beta":["responses_multi_agent=v1"]}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .Beta()
        .Responses()
        .Delete("fixture-response_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Responses()
        .PrepareDelete("fixture-response_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaResponsesInputItemsListRoute() -> TestResult {
    let params: GenBetaResponsesInputItemsListRequest = serde_json::from_str(
        r#"{"after":"fixture","include":[{"fixture":true}],"limit":1,"order":"asc","openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Responses()
        .InputItems()
        .List("fixture-response_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Responses()
        .InputItems()
        .PrepareList("fixture-response_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaResponsesInputTokensCountRoute() -> TestResult {
    let params: GenBetaResponsesInputTokensCountRequest = serde_json::from_str(
        r#"{"model":"fixture","conversation":{"fixture":true},"input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto","openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"input_tokens":1,"object":"response.input_tokens"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Responses()
        .InputTokens()
        .Count(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","conversation":{"fixture":true},"input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Responses()
        .InputTokens()
        .PrepareCount(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","conversation":{"fixture":true},"input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","conversation":{"fixture":true},"input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBetaResponsesRetrieveRoute() -> TestResult {
    let params: GenBetaResponsesRetrieveRequest = serde_json::from_str(
        r#"{"include":[{"fixture":true}],"include_obfuscation":true,"starting_after":1,"openai-beta":["responses_multi_agent=v1"],"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Beta()
        .Responses()
        .Retrieve("fixture-response_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"fixture":true},"output_tokens_details":{"fixture":true}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"fixture":true}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(
            r#"[["beta","true"],["include[fixture]","true"],["include_obfuscation","true"],["starting_after","1"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Beta()
        .Responses()
        .PrepareRetrieve("fixture-response_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(
            r#"[["beta","true"],["include[fixture]","true"],["include_obfuscation","true"],["starting_after","1"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(
            r#"[["beta","true"],["include[fixture]","true"],["include_obfuscation","true"],["starting_after","1"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""responses_multi_agent=v1""#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedCompletionsCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.completions.create")
        .expect("exact notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"fixture","prompt":"fixture","best_of":1,"echo":true,"frequency_penalty":0.5,"logit_bias":{"fixture":1},"logprobs":1,"max_tokens":1,"n":1,"presence_penalty":0.5,"seed":1,"stop":"fixture","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"fixture","temperature":0.5,"top_p":0.5,"user":"fixture","stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"fixture":true},"text":"fixture"}],"created":1,"model":"fixture","object":"text_completion","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Completions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"fixture":true},"text":"fixture"}],"created":1,"model":"fixture","object":"text_completion","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"prompt":"fixture","best_of":1,"echo":true,"frequency_penalty":0.5,"logit_bias":{"fixture":1},"logprobs":1,"max_tokens":1,"n":1,"presence_penalty":0.5,"seed":1,"stop":"fixture","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"fixture","temperature":0.5,"top_p":0.5,"user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Completions().PrepareCreate(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"prompt":"fixture","best_of":1,"echo":true,"frequency_penalty":0.5,"logit_bias":{"fixture":1},"logprobs":1,"max_tokens":1,"n":1,"presence_penalty":0.5,"seed":1,"stop":"fixture","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"fixture","temperature":0.5,"top_p":0.5,"user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"prompt":"fixture","best_of":1,"echo":true,"frequency_penalty":0.5,"logit_bias":{"fixture":1},"logprobs":1,"max_tokens":1,"n":1,"presence_penalty":0.5,"seed":1,"stop":"fixture","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"fixture","temperature":0.5,"top_p":0.5,"user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsCreateRoute() -> TestResult {
    let params: GenConversationsCreateRequest = serde_json::from_str(
        r#"{"items":[{"fixture":true}],"metadata":{"fixture":"value"},"safety_identifier":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Conversations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"items":[{"fixture":true}],"metadata":{"fixture":"value"},"safety_identifier":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Conversations().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"items":[{"fixture":true}],"metadata":{"fixture":"value"},"safety_identifier":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"items":[{"fixture":true}],"metadata":{"fixture":"value"},"safety_identifier":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"conversation.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Conversations()
        .Delete("fixture-conversation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"conversation.deleted"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Conversations()
        .PrepareDelete("fixture-conversation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsItemsCreateRoute() -> TestResult {
    let params: GenConversationsItemsCreateRequest =
        serde_json::from_str(r#"{"items":[{"fixture":true}],"include":[{"fixture":true}]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Conversations()
        .Items()
        .Create("fixture-conversation_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/fixture-conversation_id%2F%2B/items",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"{"items":[{"fixture":true}]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Conversations()
        .Items()
        .PrepareCreate("fixture-conversation_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/fixture-conversation_id%2F%2B/items",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"{"items":[{"fixture":true}]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/fixture-conversation_id%2F%2B/items",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"{"items":[{"fixture":true}]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsItemsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Conversations()
        .Items()
        .Delete("fixture-conversation_id/+", "fixture-item_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/fixture-conversation_id%2F%2B/items/fixture-item_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Conversations()
        .Items()
        .PrepareDelete("fixture-conversation_id/+", "fixture-item_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/fixture-conversation_id%2F%2B/items/fixture-item_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/fixture-conversation_id%2F%2B/items/fixture-item_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsItemsListRoute() -> TestResult {
    let params: GenConversationsItemsListRequest = serde_json::from_str(
        r#"{"after":"fixture","include":[{"fixture":true}],"limit":1,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Conversations()
        .Items()
        .List("fixture-conversation_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"fixture":true}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B/items",
        serde_json::from_str(
            r#"[["after","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Conversations()
        .Items()
        .PrepareList("fixture-conversation_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B/items",
        serde_json::from_str(
            r#"[["after","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B/items",
        serde_json::from_str(
            r#"[["after","fixture"],["include[fixture]","true"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsItemsRetrieveRoute() -> TestResult {
    let params: GenConversationsItemsRetrieveRequest =
        serde_json::from_str(r#"{"include":[{"fixture":true}]}"#)?;
    let response = if false { "" } else { r#"{"fixture":true}"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Conversations()
        .Items()
        .Retrieve("fixture-conversation_id/+", "fixture-item_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"fixture":true}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B/items/fixture-item_id%2F%2B",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Conversations().Items().PrepareRetrieve(
        "fixture-conversation_id/+",
        "fixture-item_id/+",
        &params,
    )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B/items/fixture-item_id%2F%2B",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B/items/fixture-item_id%2F%2B",
        serde_json::from_str(r#"[["include[fixture]","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Conversations()
        .Retrieve("fixture-conversation_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Conversations()
        .PrepareRetrieve("fixture-conversation_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedConversationsUpdateRoute() -> TestResult {
    let params: GenConversationsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .Conversations()
        .Update("fixture-conversation_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"metadata":{"fixture":true},"object":"conversation"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .Conversations()
        .PrepareUpdate("fixture-conversation_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/conversations/fixture-conversation_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedDecisionsCreateRoute() -> TestResult {
    let params: GenDecisionsCreateRequest = serde_json::from_str(
        r#"{"model":"fixture","input":"fixture","questions":[{"fixture":true}],"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Decisions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","input":"fixture","questions":[{"fixture":true}],"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Decisions().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","input":"fixture","questions":[{"fixture":true}],"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","input":"fixture","questions":[{"fixture":true}],"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"safety_identifier":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsCreateRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.create").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenEvalsCreateRequest = serde_json::from_str(
        r#"{"data_source_config":{"fixture":true},"testing_criteria":[{"fixture":true}],"metadata":{"fixture":"value"},"name":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Evals().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"fixture":true},"testing_criteria":[{"fixture":true}],"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Evals().PrepareCreate(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"fixture":true},"testing_criteria":[{"fixture":true}],"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"fixture":true},"testing_criteria":[{"fixture":true}],"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsDeleteRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.delete").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"eval_id":"fixture","object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Evals().Delete("fixture-eval_id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"deleted":true,"eval_id":"fixture","object":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Evals().PrepareDelete("fixture-eval_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Evals().PrepareDelete("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsListRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.list").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenEvalsListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"order":"asc","order_by":"created_at"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Evals().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["order_by","created_at"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Evals().PrepareList(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["order_by","created_at"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["order_by","created_at"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRetrieveRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.retrieve").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Evals().Retrieve("fixture-eval_id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Evals().PrepareRetrieve("fixture-eval_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Evals().PrepareRetrieve("").is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRunsCancelRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.cancel")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Evals()
        .Runs()
        .Cancel("fixture-eval_id/+", "fixture-run_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Evals()
        .Runs()
        .PrepareCancel("fixture-eval_id/+", "fixture-run_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Evals()
            .Runs()
            .PrepareCancel("", "fixture-run_id/+")
            .is_err()
    );
    assert!(
        client
            .Evals()
            .Runs()
            .PrepareCancel("fixture-eval_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRunsCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.create")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenEvalsRunsCreateRequest = serde_json::from_str(
        r#"{"data_source":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Evals()
        .Runs()
        .Create("fixture-eval_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Evals()
        .Runs()
        .PrepareCreate("fixture-eval_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Evals().Runs().PrepareCreate("", &params).is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRunsDeleteRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.delete")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture","run_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Evals()
        .Runs()
        .Delete("fixture-eval_id/+", "fixture-run_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"deleted":true,"object":"fixture","run_id":"fixture"}"#)?,
    )?;
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Evals()
        .Runs()
        .PrepareDelete("fixture-eval_id/+", "fixture-run_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Evals()
            .Runs()
            .PrepareDelete("", "fixture-run_id/+")
            .is_err()
    );
    assert!(
        client
            .Evals()
            .Runs()
            .PrepareDelete("fixture-eval_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRunsListRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.runs.list").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenEvalsRunsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc","status":"queued"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Evals()
        .Runs()
        .List("fixture-eval_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["status","queued"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Evals()
        .Runs()
        .PrepareList("fixture-eval_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["status","queued"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["status","queued"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Evals().Runs().PrepareList("", &params).is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRunsOutputItemsListRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.output_items.list")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenEvalsRunsOutputItemsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc","status":"fail"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"score":0.5,"sample":{"fixture":{"fixture":true}},"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Evals()
        .Runs()
        .OutputItems()
        .List("fixture-eval_id/+", "fixture-run_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"score":0.5,"sample":{"fixture":{"fixture":true}},"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/output_items",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["status","fail"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Evals().Runs().OutputItems().PrepareList(
        "fixture-eval_id/+",
        "fixture-run_id/+",
        &params,
    )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/output_items",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["status","fail"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/output_items",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["status","fail"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Evals()
            .Runs()
            .OutputItems()
            .PrepareList("", "fixture-run_id/+", &params)
            .is_err()
    );
    assert!(
        client
            .Evals()
            .Runs()
            .OutputItems()
            .PrepareList("fixture-eval_id/+", "", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRunsOutputItemsRetrieveRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.runs.output_items.retrieve")
            .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"score":0.5,"sample":{"fixture":{"fixture":true}},"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Evals()
        .Runs()
        .OutputItems()
        .Retrieve(
            "fixture-eval_id/+",
            "fixture-run_id/+",
            "fixture-output_item_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"datasource_item":{"fixture":{"fixture":true}},"datasource_item_id":1,"eval_id":"fixture","object":"eval.run.output_item","results":[{"name":"fixture","passed":true,"score":0.5,"sample":{"fixture":{"fixture":true}},"type":"fixture"}],"run_id":"fixture","sample":{"error":{"code":"fixture","message":"fixture"},"finish_reason":"fixture","input":[{"fixture":true}],"max_completion_tokens":1,"model":"fixture","output":[{"fixture":true}],"seed":1,"temperature":0.5,"top_p":0.5,"usage":{"cached_tokens":1,"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/output_items/fixture-output_item_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Evals().Runs().OutputItems().PrepareRetrieve(
        "fixture-eval_id/+",
        "fixture-run_id/+",
        "fixture-output_item_id/+",
    )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/output_items/fixture-output_item_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B/output_items/fixture-output_item_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Evals()
            .Runs()
            .OutputItems()
            .PrepareRetrieve("", "fixture-run_id/+", "fixture-output_item_id/+")
            .is_err()
    );
    assert!(
        client
            .Evals()
            .Runs()
            .OutputItems()
            .PrepareRetrieve("fixture-eval_id/+", "", "fixture-output_item_id/+")
            .is_err()
    );
    assert!(
        client
            .Evals()
            .Runs()
            .OutputItems()
            .PrepareRetrieve("fixture-eval_id/+", "fixture-run_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 6]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsRunsRetrieveRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.retrieve")
        .expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .Evals()
        .Runs()
        .Retrieve("fixture-eval_id/+", "fixture-run_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .Evals()
        .Runs()
        .PrepareRetrieve("fixture-eval_id/+", "fixture-run_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/fixture-eval_id%2F%2B/runs/fixture-run_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .Evals()
            .Runs()
            .PrepareRetrieve("", "fixture-run_id/+")
            .is_err()
    );
    assert!(
        client
            .Evals()
            .Runs()
            .PrepareRetrieve("fixture-eval_id/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedEvalsUpdateRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.evals.update").expect("exact notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let fixtureClient = |mock: &Mock| -> Result<openai::Client, openai::Error> {
        let captured = observed.clone();
        mock.ClientWith(
            openai::Config::New("fixture")?.WithDeprecationObserver(move |event| {
                captured.lock().expect("observer lock").push(event)
            }),
        )
    };
    let params: GenEvalsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"value"},"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client.Evals().Update("fixture-eval_id/+", &params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"data_source_config":{"fixture":true},"metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client.Evals().PrepareUpdate("fixture-eval_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/fixture-eval_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"},"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(client.Evals().PrepareUpdate("", &params).is_err());
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedSafetyAlertsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"error_type":"potentially_unintended_data_transfer","model":"fixture","object":"safety.alert","reason":"fixture","request_id":"fixture","request_paused":true,"response_id":"fixture","detailed_explanation":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Safety().Alerts().Retrieve("fixture-id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"error_type":"potentially_unintended_data_transfer","model":"fixture","object":"safety.alert","reason":"fixture","request_id":"fixture","request_paused":true,"response_id":"fixture","detailed_explanation":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/alerts/fixture-id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Safety().Alerts().PrepareRetrieve("fixture-id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/alerts/fixture-id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/alerts/fixture-id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedSafetyCasesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"entity_identifier":"fixture","notice":{"type":"warning"},"object":"safety.case","reason":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.Safety().Cases().Retrieve("fixture-id/+").await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"entity_identifier":"fixture","notice":{"type":"warning"},"object":"safety.case","reason":"fixture"}"#,
        )?,
    )?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/cases/fixture-id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.Safety().Cases().PrepareRetrieve("fixture-id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/cases/fixture-id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = prepared.OpenRaw(&client).await?;
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/safety/cases/fixture-id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
    )?;
    Ok(())
}
