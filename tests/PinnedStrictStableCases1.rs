#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::IndexedPage;
use openai::StrictStableResources as StrictStable;
#[tokio::test]
async fn PinnedStrictStable015F125BE38818B9() -> TestResult {
    let params: StrictStable::GenAudioVoiceConsentsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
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
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenAudioVoiceConsent, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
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
    let decoded: IndexedPage<StrictStable::GenAudioVoiceConsent, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable137199607D3F1730() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.delete",
    )
    .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"checkpoint.permission"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .Delete(
            "ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd",
            "cp_zc4Q7MP6XxulcVzj4MZdwsAB",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"checkpoint.permission"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions/cp_zc4Q7MP6XxulcVzj4MZdwsAB",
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
        .PrepareDelete(
            "ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd",
            "cp_zc4Q7MP6XxulcVzj4MZdwsAB",
        )?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFineTuningCheckpointsPermissionDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"checkpoint.permission"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions/cp_zc4Q7MP6XxulcVzj4MZdwsAB",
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
    let decoded: StrictStable::GenFineTuningCheckpointsPermissionDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"checkpoint.permission"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions/cp_zc4Q7MP6XxulcVzj4MZdwsAB",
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
async fn PinnedStrictStable1877819A41458C2A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.cancel")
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
        .Cancel("ft-AF1WoRqd3aJAHsqc9NY7iL8F")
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/cancel",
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
        .PrepareCancel("ft-AF1WoRqd3aJAHsqc9NY7iL8F")?;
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/cancel",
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/cancel",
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
async fn PinnedStrictStable2397D435B495A28C() -> TestResult {
    let params: StrictStable::GenVectorStoresFilesCreateRequest =
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?;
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
        .Create("vs_abc123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"},"created_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareCreate("vs_abc123", &params)?;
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
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?,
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
        "POST",
        "/v1/vector_stores/vs_abc123/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable2CD5239E3FA8A471() -> TestResult {
    let params: StrictStable::GenChatCompletionsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?;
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
        .Update("completion_id", &params)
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
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareUpdate("completion_id", &params)?;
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
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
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
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable3DB2BF37F4223F16() -> TestResult {
    let params: StrictStable::GenChatCompletionsListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable430A85A7DE5D1659() -> TestResult {
    let params: StrictStable::GenAudioVoiceConsentsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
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
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenAudioVoiceConsent, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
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
    let decoded: IndexedPage<StrictStable::GenAudioVoiceConsent, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable5760878B254B3D51() -> TestResult {
    let params: StrictStable::GenFilesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc","purpose":"purpose"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Files().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["purpose","purpose"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Files().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenFileObject, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["purpose","purpose"]]"#,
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
    let decoded: IndexedPage<StrictStable::GenFileObject, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","id":"fixture","object":"file","purpose":"assistants","status":"uploaded","status_details":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["order","asc"],["purpose","purpose"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable5AC21FA1DF934A74() -> TestResult {
    let params: StrictStable::GenBatchesCreateRequest = serde_json::from_str(
        r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id","metadata":{"foo":"string"},"output_expires_after":{"anchor":"created_at","seconds":3600}}"#,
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
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id","metadata":{"foo":"string"},"output_expires_after":{"anchor":"created_at","seconds":3600}}"#,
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
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id","metadata":{"foo":"string"},"output_expires_after":{"anchor":"created_at","seconds":3600}}"#,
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
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"input_file_id","metadata":{"foo":"string"},"output_expires_after":{"anchor":"created_at","seconds":3600}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable63D68B9C1E4B0604() -> TestResult {
    let params: StrictStable::GenVectorStoresFilesListRequest = serde_json::from_str(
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
        .Files()
        .List("vector_store_id", &params)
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
        "/v1/vector_stores/vector_store_id/files",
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
        .Files()
        .PrepareList("vector_store_id", &params)?;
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
        "/v1/vector_stores/vector_store_id/files",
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
        "/v1/vector_stores/vector_store_id/files",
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
async fn PinnedStrictStable6F1BD277F6BA3B0D() -> TestResult {
    let params: StrictStable::GenVectorStoresCreateRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"{}"#)?,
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
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable7FC0A36FD55755E1() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Batches().Cancel("batch_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"cancelled_at":1,"cancelling_at":1,"completed_at":1,"completion_window":"fixture","created_at":1,"endpoint":"fixture","error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"id":"fixture","in_progress_at":1,"input_file_id":"fixture","metadata":{"fixture":"value"},"model":"fixture","object":"batch","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"status":"validating","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches/batch_id/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Batches().PrepareCancel("batch_id")?;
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
        "/v1/batches/batch_id/cancel",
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
        "POST",
        "/v1/batches/batch_id/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable86C778EDD8F9B570() -> TestResult {
    let params: StrictStable::GenBatchesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable8F6B6252A1B8F305() -> TestResult {
    let params: StrictStable::GenVectorStoresFileBatchesListFilesRequest =
        serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable99A5CF1518A75805() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.list",
    )
    .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningCheckpointsPermissionsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .List("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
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
        .PrepareList("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenFineTuningCheckpointsPermissionListResponse, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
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
    let decoded: IndexedPage<StrictStable::GenFineTuningCheckpointsPermissionListResponse, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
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
async fn PinnedStrictStableAA76EB1E8E26AA42() -> TestResult {
    let params: StrictStable::GenAudioVoiceConsentsUpdateRequest =
        serde_json::from_str(r#"{"name":"name"}"#)?;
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
        .Update("consent_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","language":"fixture","name":"fixture","object":"audio.voice_consent"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/audio/voice_consents/consent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .PrepareUpdate("consent_id", &params)?;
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
        "POST",
        "/v1/audio/voice_consents/consent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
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
        "POST",
        "/v1/audio/voice_consents/consent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableB2F19054D5972679() -> TestResult {
    let params: StrictStable::GenChatCompletionsMessagesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableC4F5B7FAC4BFEF26() -> TestResult {
    let params: StrictStable::GenModerationsCreateRequest = serde_json::from_str(
        r#"{"input":"...text to classify goes here...","model":"omni-moderation-latest"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","model":"fixture","results":[{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Moderations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"id":"fixture","model":"fixture","results":[{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/moderations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"omni-moderation-latest","input":"...text to classify goes here..."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Moderations().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenModerationCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"id":"fixture","model":"fixture","results":[{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/moderations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"omni-moderation-latest","input":"...text to classify goes here..."}"#,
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
    let decoded: StrictStable::GenModerationCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"id":"fixture","model":"fixture","results":[{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/moderations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"omni-moderation-latest","input":"...text to classify goes here..."}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableCF241664665893C4() -> TestResult {
    let params: StrictStable::GenUploadsCompleteRequest =
        serde_json::from_str(r#"{"part_ids":["string"]}"#)?;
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
        serde_json::from_str(r#"{"part_ids":["string"]}"#)?,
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
        serde_json::from_str(r#"{"part_ids":["string"]}"#)?,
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
        serde_json::from_str(r#"{"part_ids":["string"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableD2191C88B68D4BFB() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"chat.completion.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Chat()
        .Completions()
        .Delete("completion_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"chat.completion.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
        .PrepareDelete("completion_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenChatChatCompletionDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"chat.completion.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: StrictStable::GenChatChatCompletionDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"chat.completion.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chat/completions/completion_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableDD4D0A74E7DBA385() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.list")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"metadata":{"foo":"string"}}"#)?;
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["metadata[foo]","string"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["metadata[foo]","string"]]"#)?,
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
        serde_json::from_str(r#"[["after","after"],["limit","0"],["metadata[foo]","string"]]"#)?,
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
async fn PinnedStrictStableE136EF61EB41A8C9() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.list",
    )
    .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningCheckpointsPermissionsListRequest =
        serde_json::from_str(
            r#"{"after":"after","limit":0,"order":"ascending","project_id":"project_id"}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .List("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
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
        .PrepareList("ft-AF1WoRqd3aJAHsqc9NY7iL8F", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenFineTuningCheckpointsPermissionListResponse, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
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
    let decoded: IndexedPage<StrictStable::GenFineTuningCheckpointsPermissionListResponse, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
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
async fn PinnedStrictStableED5218BA2FCF5E41() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"audio.voice.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Audio()
        .Voices()
        .Delete("voice_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"audio.voice.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voices/voice_id",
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
        .Voices()
        .PrepareDelete("voice_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenAudioVoiceDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"audio.voice.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voices/voice_id",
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
    let decoded: StrictStable::GenAudioVoiceDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"audio.voice.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voices/voice_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableFC3DE5868F31C36E() -> TestResult {
    let params: StrictStable::GenImagesGenerateRequest =
        serde_json::from_str(r#"{"prompt":"A cute baby sea otter"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"background":"transparent","created":1,"data":[{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}],"model":"fixture","output_format":"png","quality":"low","safety_identifier":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1},"usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Images().Generate(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"background":"transparent","created":1,"data":[{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}],"model":"fixture","output_format":"png","quality":"low","safety_identifier":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1},"usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"A cute baby sea otter"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Images().PrepareGenerate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenImagesResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"background":"transparent","created":1,"data":[{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}],"model":"fixture","output_format":"png","quality":"low","safety_identifier":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1},"usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"A cute baby sea otter"}"#)?,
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
    let decoded: StrictStable::GenImagesResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"background":"transparent","created":1,"data":[{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}],"model":"fixture","output_format":"png","quality":"low","safety_identifier":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1},"usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"prompt":"A cute baby sea otter"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
