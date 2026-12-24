#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::SseStream;
use openai::StrictStableResources as StrictStable;
use serde_json::{Value, json};
#[tokio::test]
async fn PinnedStrictStableSse4D01B1E529231283() -> TestResult {
    let params: StrictStable::GenChatCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-6.2-sol","messages":[{"content":"Say hello in one sentence.","role":"user","name":"name"}],"stream":true,"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"name":"name","description":"description","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"metadata":{"foo":"string"},"modalities":["text"],"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"service_tier":"auto","stop":"\n","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"name":"name","description":"description","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Chat()
        .Completions()
        .CreateStream(&params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":true,"service_tier":"auto","messages":[{"content":"Say hello in one sentence.","role":"user","name":"name"}],"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"name":"name","description":"description","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"metadata":{"foo":"string"},"modalities":["text"],"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"stop":"\n","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"name":"name","description":"description","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableSse6116CE4ADA4654FF() -> TestResult {
    let params: StrictStable::GenResponsesRetrieveRequest = serde_json::from_str(
        r#"{"stream":true,"include":["file_search_call.results"],"include_obfuscation":true,"starting_after":0}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Responses()
        .RetrieveStream("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(
            r#"[["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableSse6C25E0E6F58928BE() -> TestResult {
    let params: StrictStable::GenImagesGenerateRequest = serde_json::from_str(
        r#"{"prompt":"A cute baby sea otter","stream":true,"background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"model":"gpt-image-2.6-flare","moderation":"low","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"medium","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","style":"vivid","svg":{"model":"x","reasoning":{"effort":"none"}},"user":"user-1234"}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Images()
        .GenerateStream(&params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-image-2.6-flare","stream":true,"prompt":"A cute baby sea otter","background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"moderation":"low","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"medium","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","style":"vivid","svg":{"model":"x","reasoning":{"effort":"none"}},"user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableSse6EF5DD9332371CDF() -> TestResult {
    let params: StrictStable::GenChatCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-6.2-sol","messages":[{"content":"Say hello in one sentence.","role":"user"}],"stream":true}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Chat()
        .Completions()
        .CreateStream(&params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":true,"messages":[{"content":"Say hello in one sentence.","role":"user"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableSse74D0C2005C5ED18B() -> TestResult {
    let params: StrictStable::GenResponsesRetrieveRequest =
        serde_json::from_str(r#"{"stream":true}"#)?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Responses()
        .RetrieveStream("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["stream","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableSseC043849B548F975D() -> TestResult {
    let params: StrictStable::GenImagesGenerateRequest =
        serde_json::from_str(r#"{"prompt":"A cute baby sea otter","stream":true}"#)?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Images()
        .GenerateStream(&params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"stream":true,"prompt":"A cute baby sea otter"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableSseE87C534300AE3055() -> TestResult {
    let params: StrictStable::GenResponsesCreateRequest = serde_json::from_str(
        r#"{"stream":true,"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Responses()
        .CreateStream(&params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":true,"input":"Write a one-sentence bedtime story about a unicorn."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableSseF8C88D8B06C1B8E0() -> TestResult {
    let params: StrictStable::GenResponsesCreateRequest = serde_json::from_str(
        r#"{"stream":true,"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn.","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .StrictStable()
        .Responses()
        .CreateStream(&params)
        .await?;
    assert!(!stream.IsClosed());
    assert_eq!(
        stream.NextJson::<Value>().await?,
        Some(json!({"fixture":true}))
    );
    stream.Close();
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":true,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
