#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::StrictStableResources as StrictStable;
use openai::{IndexedList, IndexedPage};
#[tokio::test]
async fn PinnedStrictStable0D311536AF879CCA() -> TestResult {
    let params: StrictStable::GenChatCompletionsMessagesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","content_parts":[{"fixture":true}],"function_call":{"fixture":true},"id":"fixture","refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .Messages()
        .List("completion_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","content_parts":[{"fixture":true}],"function_call":{"fixture":true},"id":"fixture","refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .Messages()
        .PrepareList("completion_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenChatChatCompletionStoreMessage, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","content_parts":[{"fixture":true}],"function_call":{"fixture":true},"id":"fixture","refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<StrictStable::GenChatChatCompletionStoreMessage, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","content_parts":[{"fixture":true}],"function_call":{"fixture":true},"id":"fixture","refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable17134BC34863D517() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.retrieve",
    )
    .expect("exact source notice");
    assert_eq!(
        notice.message,
        "Retrieve is deprecated. Please swap to the paginated list method instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningCheckpointsPermissionsRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .Retrieve("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/ft-AF1WoRqd3aJAHsqc9NY7iL8F/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .PrepareRetrieve("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFineTuningCheckpointsPermissionRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/ft-AF1WoRqd3aJAHsqc9NY7iL8F/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenFineTuningCheckpointsPermissionRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/ft-AF1WoRqd3aJAHsqc9NY7iL8F/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable2002A9F5A020A56E() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .Retrieve("completion_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareRetrieve("completion_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenChatChatCompletion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenChatChatCompletion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable2A59C5DC60BBE28F() -> TestResult {
    let params: StrictStable::GenResponsesCompactRequest = serde_json::from_str(
        r#"{"model":"gpt-6.3-astra","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","service_tier":"auto","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Responses().Compact(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.3-astra","service_tier":"auto","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesCompactedResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.3-astra","service_tier":"auto","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenResponsesCompactedResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.3-astra","service_tier":"auto","image":{"context_compression":"auto"},"input":"string","instructions":"instructions","previous_response_id":"resp_123","prompt_cache_key":"prompt_cache_key","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety_identifier","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable37D09B53590EB943() -> TestResult {
    let params: StrictStable::GenVectorStoresSearchRequest =
        serde_json::from_str(r#"{"query":"string"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attributes":{"fixture":"fixture"},"content":[{"text":"fixture","type":"text"}],"file_id":"fixture","filename":"fixture","score":0.5}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Search("vs_abc123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attributes":{"fixture":"fixture"},"content":[{"text":"fixture","type":"text"}],"file_id":"fixture","filename":"fixture","score":0.5}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/search",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"query":"string"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .PrepareSearch("vs_abc123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<StrictStable::GenVectorStoreSearchResponse> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attributes":{"fixture":"fixture"},"content":[{"text":"fixture","type":"text"}],"file_id":"fixture","filename":"fixture","score":0.5}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/search",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"query":"string"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedList<StrictStable::GenVectorStoreSearchResponse> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attributes":{"fixture":"fixture"},"content":[{"text":"fixture","type":"text"}],"file_id":"fixture","filename":"fixture","score":0.5}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/search",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"query":"string"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable41C964C8F995C8E4() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .Cancel("vector_store_id", "batch_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareCancel("vector_store_id", "batch_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStoresVectorStoreFileBatch = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenVectorStoresVectorStoreFileBatch =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable53943B7CE499C9DD() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.resume")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Resume("ft-AF1WoRqd3aJAHsqc9NY7iL8F")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareResume("ft-AF1WoRqd3aJAHsqc9NY7iL8F")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFineTuningFineTuningJob = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenFineTuningFineTuningJob =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable5A4D59AAD35AF631() -> TestResult {
    let params: StrictStable::GenChatCompletionsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":0,"metadata":{"foo":"string"},"model":"model","order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["metadata[foo]","string"],["model","model"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenChatChatCompletion, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["metadata[foo]","string"],["model","model"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<StrictStable::GenChatChatCompletion, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["metadata[foo]","string"],["model","model"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable613F159ABF9127D2() -> TestResult {
    let params: StrictStable::GenChatCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-6.2-sol","messages":[{"content":"Say hello in one sentence.","role":"user"}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","messages":[{"content":"Say hello in one sentence.","role":"user"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenChatChatCompletion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","messages":[{"content":"Say hello in one sentence.","role":"user"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenChatChatCompletion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"annotations":[{"fixture":true}],"audio":{"fixture":true},"content":"fixture","function_call":{"fixture":true},"refusal":"fixture","role":"assistant","tool_calls":[{"fixture":true}]}}],"created":1,"id":"fixture","metadata":{"fixture":"value"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"chat.completion","service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens":1,"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","messages":[{"content":"Say hello in one sentence.","role":"user"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable6EDEC956204022FF() -> TestResult {
    let params: StrictStable::GenBatchesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Batches().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Batches().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenBatch, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<StrictStable::GenBatch, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable7ECC8724EBD3EDE5() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .Retrieve("vs_abc123", "vsfb_abc123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/file_batches/vsfb_abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareRetrieve("vs_abc123", "vsfb_abc123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStoresVectorStoreFileBatch = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/file_batches/vsfb_abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenVectorStoresVectorStoreFileBatch =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/file_batches/vsfb_abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable83F48F6E939DC830() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.list_events")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsListEventsRequest =
        serde_json::from_str(r#"{"after":"after","limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"data":{"fixture":true},"id":"fixture","level":"info","message":"fixture","object":"fine_tuning.job.event","type":"message"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .ListEvents("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data":{"fixture":true},"id":"fixture","level":"info","message":"fixture","object":"fine_tuning.job.event","type":"message"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/events",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareListEvents("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenFineTuningFineTuningJobEvent, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data":{"fixture":true},"id":"fixture","level":"info","message":"fixture","object":"fine_tuning.job.event","type":"message"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/events",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<StrictStable::GenFineTuningFineTuningJobEvent, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data":{"fixture":true},"id":"fixture","level":"info","message":"fixture","object":"fine_tuning.job.event","type":"message"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/events",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable8955F0902F19F266() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Models().List().await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Models().PrepareList()?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<StrictStable::GenModel> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedList<StrictStable::GenModel> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable9673BD88B5EF1B49() -> TestResult {
    let params: StrictStable::GenResponsesCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Responses().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Responses().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenResponsesResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableA8A73AB687E945A4() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.list")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenFineTuningFineTuningJob, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<StrictStable::GenFineTuningFineTuningJob, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableB1E6C14B4C6CF5B0() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Uploads()
        .Cancel("upload_abc123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/upload_abc123/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Uploads()
        .PrepareCancel("upload_abc123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenUpload = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/upload_abc123/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenUpload =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/upload_abc123/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableC3E55280E62F921A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.retrieve")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Retrieve("ft-AF1WoRqd3aJAHsqc9NY7iL8F")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareRetrieve("ft-AF1WoRqd3aJAHsqc9NY7iL8F")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFineTuningFineTuningJob = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenFineTuningFineTuningJob =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"estimated_finish":1,"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"id":"fixture","integrations":[{"type":"wandb","wandb":{"entity":"fixture","name":"fixture","project":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"type":"supervised"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableCD82215556ABB4AF() -> TestResult {
    let params: StrictStable::GenUploadsCreateRequest = serde_json::from_str(
        r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Uploads().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Uploads().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenUpload = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenUpload =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"file":{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"},"filename":"fixture","id":"fixture","object":"upload","purpose":"fixture","status":"pending"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableD135B5F8594AFF0A() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"vector_store.file.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Delete("vector_store_id", "file_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"vector_store.file.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/vector_store_id/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareDelete("vector_store_id", "file_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStoresVectorStoreFileDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"vector_store.file.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/vector_store_id/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenVectorStoresVectorStoreFileDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"vector_store.file.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/vector_store_id/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableDB256A990017A36B() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Models()
        .Retrieve("gpt-6.3-astra")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models/gpt-6.3-astra",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Models()
        .PrepareRetrieve("gpt-6.3-astra")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenModel = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models/gpt-6.3-astra",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenModel =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created":1,"id":"fixture","object":"model","owned_by":"fixture","shutdown_date":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/models/gpt-6.3-astra",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableE0A90C29CC6149CB() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Files().Retrieve("file_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Files().PrepareRetrieve("file_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFileObject = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenFileObject =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableECA11AD9FDE43F57() -> TestResult {
    let params: StrictStable::GenResponsesCompactRequest =
        serde_json::from_str(r#"{"model":"gpt-6.3-astra"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Responses().Compact(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Responses().PrepareCompact(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesCompactedResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenResponsesCompactedResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","image":{"context_compression":"enabled"},"object":"response.compaction","output":[{"fixture":true}],"safety_identifier":"fixture","service_tier":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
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
async fn PinnedStrictStableF970F2CF0FD5FF5B() -> TestResult {
    let params: StrictStable::GenResponsesRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Responses()
        .Retrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Responses()
        .PrepareRetrieve("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: StrictStable::GenResponsesResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
