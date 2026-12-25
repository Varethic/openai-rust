#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::ExtraResources as Extra;
use openai::IndexedResources as Indexed;
use openai::SseStream;
use serde_json::{Value, json};
#[tokio::test]
async fn PinnedSse03D11188278F5208() -> TestResult {
    let params: Indexed::GenBetaResponsesCreateRequest = serde_json::from_str(
        r#"{"stream":true,"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn.","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234","openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client.Beta().Responses().CreateStream(&params).await?;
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
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":true,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"multi_agent":{"enabled":true,"max_concurrent_subagents":1},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedSse040C43200DD30801() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.submit_tool_outputs")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsSubmitToolOutputsRequest =
        serde_json::from_str(r#"{"stream":true,"tool_outputs":[{}]}"#)?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: SseStream = client
        .Beta()
        .Threads()
        .Runs()
        .SubmitToolOutputsStream("thread_id", "run_id", &params)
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
        "/v1/threads/thread_id/runs/run_id/submit_tool_outputs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"stream":true,"tool_outputs":[{}]}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSse1750467F85A23726() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create_and_run")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsCreateAndRunRequest = serde_json::from_str(
        r#"{"assistant_id":"assistant_id","stream":true,"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"response_format":"auto","temperature":1,"thread":{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: SseStream = client.Beta().Threads().CreateAndRunStream(&params).await?;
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
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":true,"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"response_format":"auto","temperature":1,"thread":{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSse21ACAC76F7366489() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsCreateRequest =
        serde_json::from_str(r#"{"assistant_id":"assistant_id","stream":true}"#)?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: SseStream = client
        .Beta()
        .Threads()
        .Runs()
        .CreateStream("thread_id", &params)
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
        "/v1/threads/thread_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"stream":true,"assistant_id":"assistant_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSse282F4D10919D22BC() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsCreateRequest = serde_json::from_str(
        r#"{"assistant_id":"assistant_id","stream":true,"include":["step_details.tool_calls[*].file_search.results[*].content"],"additional_instructions":"additional_instructions","additional_messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: SseStream = client
        .Beta()
        .Threads()
        .Runs()
        .CreateStream("thread_id", &params)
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
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":true,"assistant_id":"assistant_id","additional_instructions":"additional_instructions","additional_messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSse309CD93C70664F0E() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsCreateRequest =
        serde_json::from_str(r#"{"stream":true}"#)?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .Beta()
        .Agents()
        .Sessions()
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
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"stream":true}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedSse36C14321B2F9D248() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create_and_run")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsCreateAndRunRequest =
        serde_json::from_str(r#"{"assistant_id":"assistant_id","stream":true}"#)?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: SseStream = client.Beta().Threads().CreateAndRunStream(&params).await?;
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
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"stream":true,"assistant_id":"assistant_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSse4EA17B71CDE3A76B() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.completions.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test.","stream":true}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: SseStream = client.Completions().CreateStream(&params).await?;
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
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-3.5-turbo-instruct","stream":true,"prompt":"This is a test."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSse829D8E27CADCE78A() -> TestResult {
    let params: Indexed::GenBetaResponsesRetrieveRequest = serde_json::from_str(
        r#"{"stream":true,"include":["file_search_call.results"],"include_obfuscation":true,"starting_after":0,"openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .Beta()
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
            r#"[["beta","true"],["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","true"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedSse8E121E810F589D6C() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsCreateRequest = serde_json::from_str(
        r#"{"stream":true,"access_programs":{"cyber":"standard"},"agent":{"id":"id","compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}],"updated_at":0},"agent_id":"agent_id","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"x","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .Beta()
        .Agents()
        .Sessions()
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
        "/v1/agents/sessions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"stream":true,"access_programs":{"cyber":"standard"},"agent":{"id":"id","compaction":{"async":true},"created_at":0,"default_environment":{"type":"none"},"experimental":{"time_awareness":true},"instructions":"instructions","metadata":{"foo":"string"},"model":"model","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"name","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"type":"text"},"verbosity":"low"},"tools":[{"description":"description","name":"name","parameters":{"foo":"bar"},"type":"function","async":true,"defer_loading":true}],"updated_at":0},"agent_id":"agent_id","environment":{"type":"none"},"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"expires_after":{"anchor":"last_active_at","minutes":1},"input":"x","metadata":{"foo":"string"},"prompt_cache_options":{"ttl":"30m"},"review":"none","spend_control":{"limit":1},"stream_options":{"include_obfuscation":true},"vault_ids":["string"]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedSseC58219F12D6F02D7() -> TestResult {
    let params: Indexed::GenBetaResponsesRetrieveRequest =
        serde_json::from_str(r#"{"stream":true}"#)?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .Beta()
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
        serde_json::from_str(r#"[["beta","true"],["stream","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedSseD160B7C2F7F1C22B() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.completions.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-3.5-turbo-instruct","prompt":"This is a test.","stream":true,"best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"n":1,"presence_penalty":-2,"seed":0,"stop":"\n","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: SseStream = client.Completions().CreateStream(&params).await?;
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
        "/v1/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-3.5-turbo-instruct","stream":true,"prompt":"This is a test.","best_of":0,"echo":true,"frequency_penalty":-2,"logit_bias":{"foo":0},"logprobs":0,"max_tokens":16,"n":1,"presence_penalty":-2,"seed":0,"stop":"\n","stream_options":{"include_obfuscation":true,"include_usage":true},"suffix":"test.","temperature":1,"top_p":1,"user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSseDB21A83B739DA140() -> TestResult {
    let params: Indexed::GenBetaResponsesCreateRequest = serde_json::from_str(
        r#"{"stream":true,"model":"gpt-6.2-sol","input":"Write a one-sentence bedtime story about a unicorn."}"#,
    )?;
    let fixture = format!(
        "data: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"fixture":true})
    );
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client.Beta().Responses().CreateStream(&params).await?;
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
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-6.2-sol","stream":true,"input":"Write a one-sentence bedtime story about a unicorn."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("text/event-stream", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
