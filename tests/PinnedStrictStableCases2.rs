#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::IndexedPage;
use openai::StrictStableResources as StrictStable;
#[tokio::test]
async fn PinnedStrictStable09DD80C870DBAD60() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .Retrieve("consent_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents/consent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .PrepareRetrieve("consent_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenAudioVoiceConsent = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents/consent_id",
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
    let decoded: StrictStable::GenAudioVoiceConsent =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents/consent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable14332C9A7D718312() -> TestResult {
    let params: StrictStable::GenResponsesInputTokensCountRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"input_tokens":1,"object":"response.input_tokens"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Responses()
        .InputTokens()
        .Count(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Responses()
        .InputTokens()
        .PrepareCount(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesInputTokenCountResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
    let decoded: StrictStable::GenResponsesInputTokenCountResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable1DC63D29C564A67E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.alpha.graders.run")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningAlphaGradersRunRequest = serde_json::from_str(
        r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample","item":{}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"metadata":{"errors":{"formula_parse_error":true,"invalid_variable_error":true,"model_grader_parse_error":true,"model_grader_refusal_error":true,"model_grader_server_error":true,"model_grader_server_error_details":"fixture","other_error":true,"python_grader_runtime_error":true,"python_grader_runtime_error_details":"fixture","python_grader_server_error":true,"python_grader_server_error_type":"fixture","sample_parse_error":true,"truncated_observation_error":true,"unresponsive_reward_error":true},"execution_time":0.5,"name":"fixture","sampled_model_name":"fixture","scores":{"fixture":{"fixture":true}},"token_usage":1,"type":"fixture"},"model_grader_token_usage_per_model":{"fixture":{"fixture":true}},"reward":0.5,"sub_rewards":{"fixture":{"fixture":true}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .Run(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"metadata":{"errors":{"formula_parse_error":true,"invalid_variable_error":true,"model_grader_parse_error":true,"model_grader_refusal_error":true,"model_grader_server_error":true,"model_grader_server_error_details":"fixture","other_error":true,"python_grader_runtime_error":true,"python_grader_runtime_error_details":"fixture","python_grader_server_error":true,"python_grader_server_error_type":"fixture","sample_parse_error":true,"truncated_observation_error":true,"unresponsive_reward_error":true},"execution_time":0.5,"name":"fixture","sampled_model_name":"fixture","scores":{"fixture":{"fixture":true}},"token_usage":1,"type":"fixture"},"model_grader_token_usage_per_model":{"fixture":{"fixture":true}},"reward":0.5,"sub_rewards":{"fixture":{"fixture":true}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/run",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample","item":{}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .PrepareRun(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFineTuningAlphaGraderRunResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"metadata":{"errors":{"formula_parse_error":true,"invalid_variable_error":true,"model_grader_parse_error":true,"model_grader_refusal_error":true,"model_grader_server_error":true,"model_grader_server_error_details":"fixture","other_error":true,"python_grader_runtime_error":true,"python_grader_runtime_error_details":"fixture","python_grader_server_error":true,"python_grader_server_error_type":"fixture","sample_parse_error":true,"truncated_observation_error":true,"unresponsive_reward_error":true},"execution_time":0.5,"name":"fixture","sampled_model_name":"fixture","scores":{"fixture":{"fixture":true}},"token_usage":1,"type":"fixture"},"model_grader_token_usage_per_model":{"fixture":{"fixture":true}},"reward":0.5,"sub_rewards":{"fixture":{"fixture":true}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/run",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample","item":{}}"#,
        )?,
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
    let decoded: StrictStable::GenFineTuningAlphaGraderRunResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"metadata":{"errors":{"formula_parse_error":true,"invalid_variable_error":true,"model_grader_parse_error":true,"model_grader_refusal_error":true,"model_grader_server_error":true,"model_grader_server_error_details":"fixture","other_error":true,"python_grader_runtime_error":true,"python_grader_runtime_error_details":"fixture","python_grader_server_error":true,"python_grader_server_error_type":"fixture","sample_parse_error":true,"truncated_observation_error":true,"unresponsive_reward_error":true},"execution_time":0.5,"name":"fixture","sampled_model_name":"fixture","scores":{"fixture":{"fixture":true}},"token_usage":1,"type":"fixture"},"model_grader_token_usage_per_model":{"fixture":{"fixture":true}},"reward":0.5,"sub_rewards":{"fixture":{"fixture":true}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/run",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample","item":{}}"#,
        )?,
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
async fn PinnedStrictStable266212E2601B8C80() -> TestResult {
    let params: StrictStable::GenChatCompletionsCreateRequest = serde_json::from_str(
        r#"{"messages":[{"content":"Say hello in one sentence.","role":"user","name":"name"}],"model":"gpt-6.2-sol","audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"name":"name","description":"description","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"metadata":{"foo":"string"},"modalities":["text"],"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"service_tier":"auto","stop":"\n","store":true,"stream":false,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"name":"name","description":"description","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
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
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","messages":[{"content":"Say hello in one sentence.","role":"user","name":"name"}],"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"name":"name","description":"description","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"metadata":{"foo":"string"},"modalities":["text"],"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"stop":"\n","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"name":"name","description":"description","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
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
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","messages":[{"content":"Say hello in one sentence.","role":"user","name":"name"}],"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"name":"name","description":"description","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"metadata":{"foo":"string"},"modalities":["text"],"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"stop":"\n","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"name":"name","description":"description","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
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
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","messages":[{"content":"Say hello in one sentence.","role":"user","name":"name"}],"audio":{"format":"wav","voice":"alloy"},"frequency_penalty":-2,"function_call":"none","functions":[{"name":"name","description":"description","parameters":{"foo":"bar"}}],"logit_bias":{"foo":0},"logprobs":true,"max_completion_tokens":0,"max_tokens":0,"metadata":{"foo":"string"},"modalities":["text"],"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"string","type":"content"},"presence_penalty":-2,"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"safety-identifier-1234","seed":-9007199254740991,"stop":"\n","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":1,"tool_choice":"none","tools":[{"function":{"name":"name","description":"description","parameters":{"foo":"bar"},"strict":true},"type":"function"}],"top_logprobs":0,"top_p":1,"user":"user-1234","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"city","country":"country","region":"region","timezone":"timezone"},"type":"approximate"}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable3030E6C5479B659E() -> TestResult {
    let params: StrictStable::GenVectorStoresFileBatchesListFilesRequest = serde_json::from_str(
        r#"{"after":"after","before":"before","filter":"in_progress","limit":0,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .ListFiles("vector_store_id", "batch_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["filter","in_progress"],["limit","0"],["order","asc"]]"#,
        )?,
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
        .PrepareListFiles("vector_store_id", "batch_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenVectorStoresVectorStoreFile, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["filter","in_progress"],["limit","0"],["order","asc"]]"#,
        )?,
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
    let decoded: IndexedPage<StrictStable::GenVectorStoresVectorStoreFile, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id/file_batches/batch_id/files",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["filter","in_progress"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable3DB6A4FA4282EDF0() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
    )?;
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
        .Create(&params)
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
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareCreate(&params)?;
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
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
        )?,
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
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123"}"#,
        )?,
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
async fn PinnedStrictStable49BE81389B815DA5() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.checkpoints.list")
            .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsCheckpointsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"fine_tuned_model_checkpoint":"fixture","fine_tuning_job_id":"fixture","id":"fixture","metrics":{"full_valid_loss":0.5,"full_valid_mean_token_accuracy":0.5,"step":0.5,"train_loss":0.5,"train_mean_token_accuracy":0.5,"valid_loss":0.5,"valid_mean_token_accuracy":0.5},"object":"fine_tuning.job.checkpoint","step_number":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Checkpoints()
        .List("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"fine_tuned_model_checkpoint":"fixture","fine_tuning_job_id":"fixture","id":"fixture","metrics":{"full_valid_loss":0.5,"full_valid_mean_token_accuracy":0.5,"step":0.5,"train_loss":0.5,"train_mean_token_accuracy":0.5,"valid_loss":0.5,"valid_mean_token_accuracy":0.5},"object":"fine_tuning.job.checkpoint","step_number":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/checkpoints",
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
        .Checkpoints()
        .PrepareList("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenFineTuningJobsFineTuningJobCheckpoint, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"fine_tuned_model_checkpoint":"fixture","fine_tuning_job_id":"fixture","id":"fixture","metrics":{"full_valid_loss":0.5,"full_valid_mean_token_accuracy":0.5,"step":0.5,"train_loss":0.5,"train_mean_token_accuracy":0.5,"valid_loss":0.5,"valid_mean_token_accuracy":0.5},"object":"fine_tuning.job.checkpoint","step_number":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/checkpoints",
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
    let decoded: IndexedPage<StrictStable::GenFineTuningJobsFineTuningJobCheckpoint, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"fine_tuned_model_checkpoint":"fixture","fine_tuning_job_id":"fixture","id":"fixture","metrics":{"full_valid_loss":0.5,"full_valid_mean_token_accuracy":0.5,"step":0.5,"train_loss":0.5,"train_mean_token_accuracy":0.5,"valid_loss":0.5,"valid_mean_token_accuracy":0.5},"object":"fine_tuning.job.checkpoint","step_number":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/checkpoints",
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
async fn PinnedStrictStable591C755634DD1532() -> TestResult {
    let params: StrictStable::GenVectorStoresFileBatchesCreateRequest =
        serde_json::from_str(r#"{}"#)?;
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
        .Create("vs_abc123", &params)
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
        "/v1/vector_stores/vs_abc123/file_batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareCreate("vs_abc123", &params)?;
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
        "/v1/vector_stores/vs_abc123/file_batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
        "/v1/vector_stores/vs_abc123/file_batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable5CCCFC8943465BCA() -> TestResult {
    let params: StrictStable::GenResponsesCreateRequest = serde_json::from_str(
        r#"{"access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"model":"gpt-6.2-sol","moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","service_tier":"auto","storage_routing":{"routing_key":"x"},"store":true,"stream":false,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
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
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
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
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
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
            r#"{"model":"gpt-6.2-sol","stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"continuation_id"},"context_management":[{"type":"compaction","compact_threshold":1000}],"conversation":"string","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"Write a one-sentence bedtime story about a unicorn.","instructions":"instructions","max_output_tokens":16,"max_tool_calls":0,"metadata":{"foo":"string"},"moderation":{"model":"model","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"previous_response_id","prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"prompt_cache_key":"prompt-cache-key-1234","prompt_cache_options":{"comparison_response_id":"resp_123","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"safety_identifier":"safety-identifier-1234","storage_routing":{"routing_key":"x"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":1,"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"top_logprobs":0,"top_p":1,"truncation":"auto","user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable642EFC3E32299656() -> TestResult {
    let params: StrictStable::GenVectorStoresCreateRequest = serde_json::from_str(
        r#"{"chunking_strategy":{"type":"auto"},"description":"description","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["string"],"metadata":{"foo":"string"},"name":"name"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().VectorStores().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chunking_strategy":{"type":"auto"},"description":"description","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["string"],"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chunking_strategy":{"type":"auto"},"description":"description","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["string"],"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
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
    let decoded: StrictStable::GenVectorStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chunking_strategy":{"type":"auto"},"description":"description","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["string"],"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable6FB71578C38118AB() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Retrieve("vs_abc123", "file-abc123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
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
        .PrepareRetrieve("vs_abc123", "file-abc123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStoresVectorStoreFile = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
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
    let decoded: StrictStable::GenVectorStoresVectorStoreFile =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable82886EA11C964B44() -> TestResult {
    let params: StrictStable::GenVectorStoresUpdateRequest = serde_json::from_str(
        r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"foo":"string"},"name":"name"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Update("vector_store_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .PrepareUpdate("vector_store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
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
    let decoded: StrictStable::GenVectorStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable874EE079EFFFE9C4() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Models()
        .Delete("YOUR_FINE_TUNED_MODEL_ID")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/models/YOUR_FINE_TUNED_MODEL_ID",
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
        .PrepareDelete("YOUR_FINE_TUNED_MODEL_ID")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenModelDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/models/YOUR_FINE_TUNED_MODEL_ID",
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
    let decoded: StrictStable::GenModelDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/models/YOUR_FINE_TUNED_MODEL_ID",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable93E341ABBE3EBE09() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"vector_store.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Delete("vector_store_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"vector_store.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/vector_store_id",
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
        .PrepareDelete("vector_store_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStoreDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"vector_store.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/vector_store_id",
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
    let decoded: StrictStable::GenVectorStoreDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"vector_store.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable9EED2C4A659B55F1() -> TestResult {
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
        serde_json::from_str(
            r#"{"after":"after","limit":0,"order":"ascending","project_id":"project_id"}"#,
        )?;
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
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","ascending"],["project_id","project_id"]]"#,
        )?,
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
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","ascending"],["project_id","project_id"]]"#,
        )?,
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
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","ascending"],["project_id","project_id"]]"#,
        )?,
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
async fn PinnedStrictStableABD68F340FE01D94() -> TestResult {
    let params: StrictStable::GenBatchesCreateRequest = serde_json::from_str(
        r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Batches().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Batches().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenBatch = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id"}"#,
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
    let decoded: StrictStable::GenBatch =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableB348E05574A62815() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsCreateRequest = serde_json::from_str(
        r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"my-wandb-project","entity":"entity","name":"name","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}}},"seed":42,"suffix":"x","validation_file":"file-abc123"}"#,
    )?;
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
        .Create(&params)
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
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"my-wandb-project","entity":"entity","name":"name","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}}},"seed":42,"suffix":"x","validation_file":"file-abc123"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareCreate(&params)?;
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
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"my-wandb-project","entity":"entity","name":"name","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}}},"seed":42,"suffix":"x","validation_file":"file-abc123"}"#,
        )?,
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
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1-mini-2025-04-14","training_file":"file-abc123","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"my-wandb-project","entity":"entity","name":"name","tags":["custom-tag"]}}],"metadata":{"foo":"string"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":"auto","beta":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}},"reinforcement":{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"hyperparameters":{"batch_size":"auto","compute_multiplier":"auto","eval_interval":"auto","eval_samples":"auto","learning_rate_multiplier":"auto","n_epochs":"auto","reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"}}},"seed":42,"suffix":"x","validation_file":"file-abc123"}"#,
        )?,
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
async fn PinnedStrictStableC789EC4631485FCA() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"audio.voice_consent"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .Delete("consent_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"audio.voice_consent"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voice_consents/consent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .PrepareDelete("consent_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenAudioVoiceConsentDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"audio.voice_consent"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voice_consents/consent_id",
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
    let decoded: StrictStable::GenAudioVoiceConsentDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"audio.voice_consent"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voice_consents/consent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableD02518836B2C554B() -> TestResult {
    let params: StrictStable::GenResponsesInputTokensCountRequest = serde_json::from_str(
        r#"{"conversation":"string","input":"string","instructions":"instructions","model":"model","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"input_tokens":1,"object":"response.input_tokens"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Responses()
        .InputTokens()
        .Count(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","conversation":"string","input":"string","instructions":"instructions","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Responses()
        .InputTokens()
        .PrepareCount(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenResponsesInputTokenCountResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","conversation":"string","input":"string","instructions":"instructions","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto"}"#,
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
    let decoded: StrictStable::GenResponsesInputTokenCountResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","conversation":"string","input":"string","instructions":"instructions","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableD4C5EFDFC18A0E8C() -> TestResult {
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
        .Cancel("resp_677efb5139a88190b512bc3fef8e535d")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"model":{"fixture":true},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"comparison_reusable_tokens":1,"reason":"model_changed","type":"cache_miss"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Responses()
        .PrepareCancel("resp_677efb5139a88190b512bc3fef8e535d")?;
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
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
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
async fn PinnedStrictStableDE0C186CB76D7D2B() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Batches().Retrieve("batch_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches/batch_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Batches()
        .PrepareRetrieve("batch_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenBatch = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches/batch_id",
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
    let decoded: StrictStable::GenBatch =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches/batch_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableE2E309FADE1AEDE7() -> TestResult {
    let params: StrictStable::GenVectorStoresUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Update("vector_store_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .PrepareUpdate("vector_store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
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
    let decoded: StrictStable::GenVectorStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableEE77889CB7027C6D() -> TestResult {
    let params: StrictStable::GenUploadsCompleteRequest =
        serde_json::from_str(r#"{"part_ids":["string"],"md5":"md5"}"#)?;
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
        .Complete("upload_abc123", &params)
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
        "/v1/uploads/upload_abc123/complete",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"part_ids":["string"],"md5":"md5"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Uploads()
        .PrepareComplete("upload_abc123", &params)?;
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
        "/v1/uploads/upload_abc123/complete",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"part_ids":["string"],"md5":"md5"}"#)?,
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
        "/v1/uploads/upload_abc123/complete",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"part_ids":["string"],"md5":"md5"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableFE14C7729CC5BE7D() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Retrieve("vector_store_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id",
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
        .PrepareRetrieve("vector_store_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenVectorStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id",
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
    let decoded: StrictStable::GenVectorStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vector_store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
