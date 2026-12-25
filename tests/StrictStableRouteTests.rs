// Generated native loopback route/request/response tests.
#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::StrictStableResources::*;
use serde_json::Value;

#[tokio::test]
async fn PinnedAudioVoiceConsentsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"audio.voice_consent"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .Delete("fixture-consent_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"audio.voice_consent"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .PrepareDelete("fixture-consent_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAudioVoiceConsentsListRoute() -> TestResult {
    let params: GenAudioVoiceConsentsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"language":"fixture","name":"fixture","object":"audio.voice_consent"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"language":"fixture","name":"fixture","object":"audio.voice_consent"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAudioVoiceConsentsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"language":"fixture","name":"fixture","object":"audio.voice_consent"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .Retrieve("fixture-consent_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"language":"fixture","name":"fixture","object":"audio.voice_consent"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .PrepareRetrieve("fixture-consent_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAudioVoiceConsentsUpdateRoute() -> TestResult {
    let params: GenAudioVoiceConsentsUpdateRequest = serde_json::from_str(r#"{"name":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"language":"fixture","name":"fixture","object":"audio.voice_consent"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .Update("fixture-consent_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"language":"fixture","name":"fixture","object":"audio.voice_consent"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Audio()
        .VoiceConsents()
        .PrepareUpdate("fixture-consent_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/audio/voice_consents/fixture-consent_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedAudioVoicesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"audio.voice.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Audio()
        .Voices()
        .Delete("fixture-voice_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"audio.voice.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voices/fixture-voice_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Audio()
        .Voices()
        .PrepareDelete("fixture-voice_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voices/fixture-voice_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/audio/voices/fixture-voice_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBatchesCancelRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Batches()
        .Cancel("fixture-batch_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches/fixture-batch_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Batches()
        .PrepareCancel("fixture-batch_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches/fixture-batch_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches/fixture-batch_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBatchesCreateRoute() -> TestResult {
    let params: GenBatchesCreateRequest = serde_json::from_str(
        r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"fixture","metadata":{"fixture":"value"},"output_expires_after":{"anchor":"created_at","seconds":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Batches().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"fixture","metadata":{"fixture":"value"},"output_expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Batches().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"fixture","metadata":{"fixture":"value"},"output_expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"completion_window":"24h","endpoint":"/v1/responses","input_file_id":"fixture","metadata":{"fixture":"value"},"output_expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBatchesListRoute() -> TestResult {
    let params: GenBatchesListRequest = serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Batches().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Batches().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedBatchesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Batches()
        .Retrieve("fixture-batch_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","completion_window":"fixture","created_at":1,"endpoint":"fixture","input_file_id":"fixture","object":"batch","status":"validating","cancelled_at":1,"cancelling_at":1,"completed_at":1,"error_file_id":"fixture","errors":{"data":[{"code":"fixture","line":1,"message":"fixture","param":"fixture"}],"object":"fixture"},"expired_at":1,"expires_at":1,"failed_at":1,"finalizing_at":1,"in_progress_at":1,"metadata":{"fixture":"value"},"model":"fixture","output_file_id":"fixture","request_counts":{"completed":1,"failed":1,"total":1},"usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches/fixture-batch_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Batches()
        .PrepareRetrieve("fixture-batch_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches/fixture-batch_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/batches/fixture-batch_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedChatCompletionsCreateRoute() -> TestResult {
    let params: GenChatCompletionsCreateRequest = serde_json::from_str(
        r#"{"model":"fixture","service_tier":"auto","messages":[{"fixture":true}],"audio":{"format":"wav","voice":{"fixture":true}},"frequency_penalty":0.5,"function_call":"none","functions":[{"name":"fixture","description":"fixture","parameters":{"fixture":true}}],"logit_bias":{"fixture":1},"logprobs":true,"max_completion_tokens":1,"max_tokens":1,"metadata":{"fixture":"value"},"modalities":["text"],"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"fixture","type":"content"},"presence_penalty":0.5,"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"fixture","seed":1,"stop":"fixture","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":0.5,"tool_choice":"none","tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"user":"fixture","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"fixture","country":"fixture","region":"fixture","timezone":"fixture"},"type":"approximate"}},"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Chat()
        .Completions()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"service_tier":"auto","messages":[{"fixture":true}],"audio":{"format":"wav","voice":{"fixture":true}},"frequency_penalty":0.5,"function_call":"none","functions":[{"name":"fixture","description":"fixture","parameters":{"fixture":true}}],"logit_bias":{"fixture":1},"logprobs":true,"max_completion_tokens":1,"max_tokens":1,"metadata":{"fixture":"value"},"modalities":["text"],"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"fixture","type":"content"},"presence_penalty":0.5,"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"fixture","seed":1,"stop":"fixture","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":0.5,"tool_choice":"none","tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"user":"fixture","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"fixture","country":"fixture","region":"fixture","timezone":"fixture"},"type":"approximate"}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"service_tier":"auto","messages":[{"fixture":true}],"audio":{"format":"wav","voice":{"fixture":true}},"frequency_penalty":0.5,"function_call":"none","functions":[{"name":"fixture","description":"fixture","parameters":{"fixture":true}}],"logit_bias":{"fixture":1},"logprobs":true,"max_completion_tokens":1,"max_tokens":1,"metadata":{"fixture":"value"},"modalities":["text"],"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"fixture","type":"content"},"presence_penalty":0.5,"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"fixture","seed":1,"stop":"fixture","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":0.5,"tool_choice":"none","tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"user":"fixture","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"fixture","country":"fixture","region":"fixture","timezone":"fixture"},"type":"approximate"}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"service_tier":"auto","messages":[{"fixture":true}],"audio":{"format":"wav","voice":{"fixture":true}},"frequency_penalty":0.5,"function_call":"none","functions":[{"name":"fixture","description":"fixture","parameters":{"fixture":true}}],"logit_bias":{"fixture":1},"logprobs":true,"max_completion_tokens":1,"max_tokens":1,"metadata":{"fixture":"value"},"modalities":["text"],"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"n":1,"parallel_tool_calls":true,"prediction":{"content":"fixture","type":"content"},"presence_penalty":0.5,"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning_effort":"none","response_format":{"type":"text"},"safety_identifier":"fixture","seed":1,"stop":"fixture","store":true,"stream_options":{"include_obfuscation":true,"include_usage":true},"temperature":0.5,"tool_choice":"none","tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"user":"fixture","verbosity":"low","web_search_options":{"search_context_size":"low","user_location":{"approximate":{"city":"fixture","country":"fixture","region":"fixture","timezone":"fixture"},"type":"approximate"}}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedChatCompletionsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"chat.completion.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Chat()
        .Completions()
        .Delete("fixture-completion_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"chat.completion.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareDelete("fixture-completion_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedChatCompletionsListRoute() -> TestResult {
    let params: GenChatCompletionsListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"metadata":{"fixture":"value"},"model":"fixture","order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Chat()
        .Completions()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","value"],["model","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","value"],["model","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","value"],["model","fixture"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedChatCompletionsMessagesListRoute() -> TestResult {
    let params: GenChatCompletionsMessagesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}],"id":"fixture","content_parts":[{"fixture":true}]}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Chat()
        .Completions()
        .Messages()
        .List("fixture-completion_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}],"id":"fixture","content_parts":[{"fixture":true}]}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/fixture-completion_id%2F%2B/messages",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Chat()
        .Completions()
        .Messages()
        .PrepareList("fixture-completion_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/fixture-completion_id%2F%2B/messages",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/fixture-completion_id%2F%2B/messages",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedChatCompletionsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Chat()
        .Completions()
        .Retrieve("fixture-completion_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareRetrieve("fixture-completion_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedChatCompletionsUpdateRoute() -> TestResult {
    let params: GenChatCompletionsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Chat()
        .Completions()
        .Update("fixture-completion_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","choices":[{"finish_reason":"stop","index":1,"logprobs":{"content":[{"fixture":true}],"refusal":[{"fixture":true}]},"message":{"content":"fixture","refusal":"fixture","role":"assistant","annotations":[{"fixture":true}],"audio":{"fixture":true},"function_call":{"fixture":true},"tool_calls":[{"fixture":true}]}}],"created":1,"model":"fixture","object":"chat.completion","metadata":{"fixture":"value"},"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"service_tier":"auto","system_fingerprint":"fixture","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1,"completion_tokens_details":{"accepted_prediction_tokens":1,"audio_tokens":1,"reasoning_tokens":1,"rejected_prediction_tokens":1,"text_tokens":1},"prompt_tokens_details":{"audio_tokens":1,"cache_write_tokens":1,"cached_tokens":1,"image_tokens":1,"text_tokens":1}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Chat()
        .Completions()
        .PrepareUpdate("fixture-completion_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/chat/completions/fixture-completion_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"fixture":"value"}}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedFilesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"file"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Files()
        .Delete("fixture-file_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"id":"fixture","deleted":true,"object":"file"}"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Files()
        .PrepareDelete("fixture-file_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedFilesListRoute() -> TestResult {
    let params: GenFilesListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"order":"asc","purpose":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Files().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/files",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["purpose","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Files().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/files",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["purpose","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/files",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","asc"],["purpose","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedFilesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Files()
        .Retrieve("fixture-file_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Files()
        .PrepareRetrieve("fixture-file_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningAlphaGradersRunRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.alpha.graders.run")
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
    let params: GenFineTuningAlphaGradersRunRequest = serde_json::from_str(
        r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"},"model_sample":"fixture","item":{"fixture":true}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"metadata":{"errors":{"formula_parse_error":true,"invalid_variable_error":true,"model_grader_parse_error":true,"model_grader_refusal_error":true,"model_grader_server_error":true,"model_grader_server_error_details":"fixture","other_error":true,"python_grader_runtime_error":true,"python_grader_runtime_error_details":"fixture","python_grader_server_error":true,"python_grader_server_error_type":"fixture","sample_parse_error":true,"truncated_observation_error":true,"unresponsive_reward_error":true},"execution_time":0.5,"name":"fixture","sampled_model_name":"fixture","scores":{"fixture":{"fixture":true}},"token_usage":1,"type":"fixture"},"model_grader_token_usage_per_model":{"fixture":{"fixture":true}},"reward":0.5,"sub_rewards":{"fixture":{"fixture":true}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .Run(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"metadata":{"errors":{"formula_parse_error":true,"invalid_variable_error":true,"model_grader_parse_error":true,"model_grader_refusal_error":true,"model_grader_server_error":true,"model_grader_server_error_details":"fixture","other_error":true,"python_grader_runtime_error":true,"python_grader_runtime_error_details":"fixture","python_grader_server_error":true,"python_grader_server_error_type":"fixture","sample_parse_error":true,"truncated_observation_error":true,"unresponsive_reward_error":true},"execution_time":0.5,"name":"fixture","sampled_model_name":"fixture","scores":{"fixture":{"fixture":true}},"token_usage":1,"type":"fixture"},"model_grader_token_usage_per_model":{"fixture":{"fixture":true}},"reward":0.5,"sub_rewards":{"fixture":{"fixture":true}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/run",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"},"model_sample":"fixture","item":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .PrepareRun(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/run",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"},"model_sample":"fixture","item":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/run",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"},"model_sample":"fixture","item":{"fixture":true}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
async fn PinnedFineTuningAlphaGradersValidateRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.fine_tuning.alpha.graders.validate")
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
    let params: GenFineTuningAlphaGradersValidateRequest = serde_json::from_str(
        r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .Validate(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .PrepareValidate(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
async fn PinnedFineTuningCheckpointsPermissionsCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.create",
    )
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
    let params: GenFineTuningCheckpointsPermissionsCreateRequest =
        serde_json::from_str(r#"{"project_ids":["fixture"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .Create("fixture-fine_tuned_model_checkpoint/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .PrepareCreate("fixture-fine_tuned_model_checkpoint/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["fixture"]}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Checkpoints()
            .Permissions()
            .PrepareCreate("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningCheckpointsPermissionsDeleteRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.delete",
    )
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
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"checkpoint.permission"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .Delete(
            "fixture-fine_tuned_model_checkpoint/+",
            "fixture-permission_id/+",
        )
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"checkpoint.permission"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions/fixture-permission_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .PrepareDelete(
            "fixture-fine_tuned_model_checkpoint/+",
            "fixture-permission_id/+",
        )?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions/fixture-permission_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions/fixture-permission_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Checkpoints()
            .Permissions()
            .PrepareDelete("", "fixture-permission_id/+")
            .is_err()
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Checkpoints()
            .Permissions()
            .PrepareDelete("fixture-fine_tuned_model_checkpoint/+", "")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 5]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningCheckpointsPermissionsListRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.list",
    )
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
    let params: GenFineTuningCheckpointsPermissionsListRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"order":"ascending","project_id":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .List("fixture-fine_tuned_model_checkpoint/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"object":"list","has_more":false,"last_id":"fixture-cursor"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","ascending"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .PrepareList("fixture-fine_tuned_model_checkpoint/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","ascending"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","ascending"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Checkpoints()
            .Permissions()
            .PrepareList("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningCheckpointsPermissionsRetrieveRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.retrieve",
    )
    .expect("exact notice");
    assert_eq!(
        notice.message,
        "Retrieve is deprecated. Please swap to the paginated list method instead."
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
    let params: GenFineTuningCheckpointsPermissionsRetrieveRequest = serde_json::from_str(
        r#"{"after":"fixture","limit":1,"order":"ascending","project_id":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"has_more":true,"object":"list","first_id":"fixture","last_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .Retrieve("fixture-fine_tuned_model_checkpoint/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"object":"checkpoint.permission","project_id":"fixture"}],"has_more":true,"object":"list","first_id":"fixture","last_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","ascending"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .PrepareRetrieve("fixture-fine_tuned_model_checkpoint/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","ascending"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/checkpoints/fixture-fine_tuned_model_checkpoint%2F%2B/permissions",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["order","ascending"],["project_id","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Checkpoints()
            .Permissions()
            .PrepareRetrieve("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningJobsCancelRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.cancel")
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
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Cancel("fixture-fine_tuning_job_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareCancel("fixture-fine_tuning_job_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Jobs()
            .PrepareCancel("")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningJobsCheckpointsListRoute() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.checkpoints.list")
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
    let params: GenFineTuningJobsCheckpointsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"fine_tuned_model_checkpoint":"fixture","fine_tuning_job_id":"fixture","metrics":{"full_valid_loss":0.5,"full_valid_mean_token_accuracy":0.5,"step":0.5,"train_loss":0.5,"train_mean_token_accuracy":0.5,"valid_loss":0.5,"valid_mean_token_accuracy":0.5},"object":"fine_tuning.job.checkpoint","step_number":1}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Checkpoints()
        .List("fixture-fine_tuning_job_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"fine_tuned_model_checkpoint":"fixture","fine_tuning_job_id":"fixture","metrics":{"full_valid_loss":0.5,"full_valid_mean_token_accuracy":0.5,"step":0.5,"train_loss":0.5,"train_mean_token_accuracy":0.5,"valid_loss":0.5,"valid_mean_token_accuracy":0.5},"object":"fine_tuning.job.checkpoint","step_number":1}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/checkpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Checkpoints()
        .PrepareList("fixture-fine_tuning_job_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/checkpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/checkpoints",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Jobs()
            .Checkpoints()
            .PrepareList("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningJobsCreateRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.create")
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
    let params: GenFineTuningJobsCreateRequest = serde_json::from_str(
        r#"{"model":"fixture","training_file":"fixture","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}},"seed":1,"suffix":"fixture","validation_file":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","training_file":"fixture","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}},"seed":1,"suffix":"fixture","validation_file":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareCreate(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","training_file":"fixture","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}},"seed":1,"suffix":"fixture","validation_file":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","training_file":"fixture","hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}},"seed":1,"suffix":"fixture","validation_file":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
async fn PinnedFineTuningJobsListRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.list")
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
    let params: GenFineTuningJobsListRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1,"metadata":{"fixture":"fixture"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareList(&params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs",
        serde_json::from_str(
            r#"[["after","fixture"],["limit","1"],["metadata[fixture]","fixture"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
async fn PinnedFineTuningJobsListEventsRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.list_events")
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
    let params: GenFineTuningJobsListEventsRequest =
        serde_json::from_str(r#"{"after":"fixture","limit":1}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"level":"info","message":"fixture","object":"fine_tuning.job.event","data":{"fixture":true},"type":"message"}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .ListEvents("fixture-fine_tuning_job_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"level":"info","message":"fixture","object":"fine_tuning.job.event","data":{"fixture":true},"type":"message"}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/events",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareListEvents("fixture-fine_tuning_job_id/+", &params)?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/events",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/events",
        serde_json::from_str(r#"[["after","fixture"],["limit","1"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Jobs()
            .PrepareListEvents("", &params)
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningJobsPauseRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.pause")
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
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Pause("fixture-fine_tuning_job_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PreparePause("fixture-fine_tuning_job_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/pause",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Jobs()
            .PreparePause("")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningJobsResumeRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.resume")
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
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Resume("fixture-fine_tuning_job_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareResume("fixture-fine_tuning_job_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B/resume",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Jobs()
            .PrepareResume("")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedFineTuningJobsRetrieveRoute() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.retrieve")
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
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#
    };
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let actual = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .Retrieve("fixture-fine_tuning_job_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture","param":"fixture"},"fine_tuned_model":"fixture","finished_at":1,"hyperparameters":{"batch_size":"auto","learning_rate_multiplier":"auto","n_epochs":"auto"},"model":"fixture","object":"fine_tuning.job","organization_id":"fixture","result_files":["fixture"],"seed":1,"status":"validating_files","trained_tokens":1,"training_file":"fixture","validation_file":"fixture","estimated_finish":1,"integrations":[{"type":"wandb","wandb":{"project":"fixture","entity":"fixture","name":"fixture","tags":["fixture"]}}],"metadata":{"fixture":"value"},"method":{"type":"supervised","dpo":{"hyperparameters":{"batch_size":{"fixture":true},"beta":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}},"reinforcement":{"grader":{"fixture":true},"hyperparameters":{"batch_size":{"fixture":true},"compute_multiplier":{"fixture":true},"eval_interval":{"fixture":true},"eval_samples":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true},"reasoning_effort":"default"}},"supervised":{"hyperparameters":{"batch_size":{"fixture":true},"learning_rate_multiplier":{"fixture":true},"n_epochs":{"fixture":true}}}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = fixtureClient(&mock)?;
    let prepared = client
        .StrictStable()
        .FineTuning()
        .Jobs()
        .PrepareRetrieve("fixture-fine_tuning_job_id/+")?;
    assert_eq!(prepared.OperationNotice(), Some(notice));
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/fine_tuning/jobs/fixture-fine_tuning_job_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    assert!(
        client
            .StrictStable()
            .FineTuning()
            .Jobs()
            .PrepareRetrieve("")
            .is_err()
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 4]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedImagesGenerateRoute() -> TestResult {
    let params: GenImagesGenerateRequest = serde_json::from_str(
        r#"{"model":"fixture","prompt":"fixture","background":"transparent","complexity":"low","frame_count":1,"frame_duration_ms":1,"moderation":"low","n":1,"output_compression":1,"output_format":"png","partial_images":1,"quality":"low","response_format":"url","safety_identifier":"fixture","size":"fixture","style":"vivid","svg":{"model":"fixture","reasoning":{"effort":"none"}},"user":"fixture","stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created":1,"background":"transparent","data":[{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}],"model":"fixture","output_format":"png","quality":"low","safety_identifier":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1},"usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Images().Generate(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"created":1,"background":"transparent","data":[{"b64_json":"fixture","encrypted_edit_state":"fixture","revised_prompt":"fixture","url":"fixture"}],"model":"fixture","output_format":"png","quality":"low","safety_identifier":"fixture","size":"fixture","svg_usage":{"input_tokens":1,"model":"fixture","output_tokens":1,"reasoning_tokens":1,"total_tokens":1},"usage":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"output_tokens_details":{"image_tokens":1,"text_tokens":1}}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"prompt":"fixture","background":"transparent","complexity":"low","frame_count":1,"frame_duration_ms":1,"moderation":"low","n":1,"output_compression":1,"output_format":"png","partial_images":1,"quality":"low","response_format":"url","safety_identifier":"fixture","size":"fixture","style":"vivid","svg":{"model":"fixture","reasoning":{"effort":"none"}},"user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Images().PrepareGenerate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"prompt":"fixture","background":"transparent","complexity":"low","frame_count":1,"frame_duration_ms":1,"moderation":"low","n":1,"output_compression":1,"output_format":"png","partial_images":1,"quality":"low","response_format":"url","safety_identifier":"fixture","size":"fixture","style":"vivid","svg":{"model":"fixture","reasoning":{"effort":"none"}},"user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/images/generations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","stream":false,"prompt":"fixture","background":"transparent","complexity":"low","frame_count":1,"frame_duration_ms":1,"moderation":"low","n":1,"output_compression":1,"output_format":"png","partial_images":1,"quality":"low","response_format":"url","safety_identifier":"fixture","size":"fixture","style":"vivid","svg":{"model":"fixture","reasoning":{"effort":"none"}},"user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedModelsDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Models()
        .Delete("fixture-model/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"id":"fixture","deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/models/fixture-model%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Models()
        .PrepareDelete("fixture-model/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/models/fixture-model%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/models/fixture-model%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedModelsListRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created":1,"object":"model","owned_by":"fixture","shutdown_date":"fixture"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Models().List().await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created":1,"object":"model","owned_by":"fixture","shutdown_date":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Models().PrepareList()?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedModelsRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created":1,"object":"model","owned_by":"fixture","shutdown_date":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Models()
        .Retrieve("fixture-model/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created":1,"object":"model","owned_by":"fixture","shutdown_date":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/models/fixture-model%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Models()
        .PrepareRetrieve("fixture-model/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/models/fixture-model%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/models/fixture-model%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedModerationsCreateRoute() -> TestResult {
    let params: GenModerationsCreateRequest =
        serde_json::from_str(r#"{"model":"fixture","input":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","model":"fixture","results":[{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Moderations().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","model":"fixture","results":[{"categories":{"harassment":true,"harassment/threatening":true,"hate":true,"hate/threatening":true,"illicit":true,"illicit/violent":true,"self-harm":true,"self-harm/instructions":true,"self-harm/intent":true,"sexual":true,"sexual/minors":true,"violence":true,"violence/graphic":true},"category_applied_input_types":{"harassment":["text"],"harassment/threatening":["text"],"hate":["text"],"hate/threatening":["text"],"illicit":["text"],"illicit/violent":["text"],"self-harm":["text"],"self-harm/instructions":["text"],"self-harm/intent":["text"],"sexual":["text"],"sexual/minors":["text"],"violence":["text"],"violence/graphic":["text"]},"category_scores":{"harassment":0.5,"harassment/threatening":0.5,"hate":0.5,"hate/threatening":0.5,"illicit":0.5,"illicit/violent":0.5,"self-harm":0.5,"self-harm/instructions":0.5,"self-harm/intent":0.5,"sexual":0.5,"sexual/minors":0.5,"violence":0.5,"violence/graphic":0.5},"flagged":true}]}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/moderations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"fixture","input":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Moderations().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/moderations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"fixture","input":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/moderations",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"model":"fixture","input":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedResponsesCancelRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Responses()
        .Cancel("fixture-response_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/fixture-response_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Responses()
        .PrepareCancel("fixture-response_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/fixture-response_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/fixture-response_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedResponsesCompactRoute() -> TestResult {
    let params: GenResponsesCompactRequest = serde_json::from_str(
        r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"fixture":true}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Responses().Compact(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"object":"response.compaction","output":[{"fixture":true}],"usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"image":{"context_compression":"enabled"},"safety_identifier":"fixture","service_tier":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Responses().PrepareCompact(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/compact",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","service_tier":"auto","image":{"context_compression":"auto"},"input":"fixture","instructions":"fixture","previous_response_id":"fixture","prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","tools":[{"fixture":true}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedResponsesCreateRoute() -> TestResult {
    let params: GenResponsesCreateRequest = serde_json::from_str(
        r#"{"model":{"fixture":true},"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":"fixture","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"fixture","instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture","stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Responses().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":"fixture","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"fixture","instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Responses().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":"fixture","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"fixture","instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":{"fixture":true},"stream":false,"service_tier":"auto","access_programs":{"cyber":"standard"},"background":true,"background_options":{"completion_window":"soonest","continuation_id":"fixture"},"context_management":[{"type":"fixture","compact_threshold":1}],"conversation":"fixture","image":{"context_compression":"auto"},"include":["file_search_call.results"],"input":"fixture","instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"value"},"moderation":{"model":"fixture","policy":{"input":{"mode":"score"},"output":{"mode":"score"}}},"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","prewarm":true,"ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","storage_routing":{"routing_key":"fixture"},"store":true,"stream_options":{"include_obfuscation":true},"temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","user":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedResponsesDeleteRoute() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    client
        .StrictStable()
        .Responses()
        .Delete("fixture-response_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(())?,
        serde_json::from_str::<Value>(r#"null"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Responses()
        .PrepareDelete("fixture-response_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        ("*/*", serde_json::from_str::<Option<String>>(r#"null"#)?),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedResponsesInputItemsListRoute() -> TestResult {
    let params: GenResponsesInputItemsListRequest = serde_json::from_str(
        r#"{"after":"fixture","include":["file_search_call.results"],"limit":1,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B/input_items",
        serde_json::from_str(
            r#"[["after","fixture"],["include","file_search_call.results"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Responses()
        .InputItems()
        .PrepareList("fixture-response_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B/input_items",
        serde_json::from_str(
            r#"[["after","fixture"],["include","file_search_call.results"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B/input_items",
        serde_json::from_str(
            r#"[["after","fixture"],["include","file_search_call.results"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedResponsesInputTokensCountRoute() -> TestResult {
    let params: GenResponsesInputTokensCountRequest = serde_json::from_str(
        r#"{"model":"fixture","conversation":"fixture","input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"input_tokens":1,"object":"response.input_tokens"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Responses()
        .InputTokens()
        .Count(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","conversation":"fixture","input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Responses()
        .InputTokens()
        .PrepareCount(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","conversation":"fixture","input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"fixture","conversation":"fixture","input":"fixture","instructions":"fixture","parallel_tool_calls":true,"personality":"fixture","previous_response_id":"fixture","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedResponsesRetrieveRoute() -> TestResult {
    let params: GenResponsesRetrieveRequest = serde_json::from_str(
        r#"{"include":["file_search_call.results"],"include_obfuscation":true,"starting_after":1,"stream":false}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Responses()
        .Retrieve("fixture-response_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","access_programs":{"cyber":"standard"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"message":"fixture"}},"param":"fixture","type":"fixture"},"incomplete_details":{"reason":"max_output_tokens"},"instructions":"fixture","metadata":{"fixture":"value"},"model":{"fixture":true},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"temperature":0.5,"tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"image":{"context_compression":"enabled"},"input_transformations":[{"id":"fixture","action":"removed","reason":"organization_mismatch","type":"reasoning"}],"max_output_tokens":1,"max_tool_calls":1,"moderation":{"input":{"fixture":true},"output":{"fixture":true}},"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"cache_missed_tokens":1,"reason":"model_changed","type":"cache_miss","comparison_reusable_tokens":1},"prompt_cache_key":"fixture","prompt_cache_options":{"mode":"implicit","ttl":"30m","comparison_response_id":"fixture"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","text":{"format":{"fixture":true},"verbosity":"low"},"tool_usage":{"image_gen":{"input_tokens":1,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":1,"cached_tokens":1,"cached_tokens_details":{"cached_image_tokens":1,"cached_text_tokens":1},"output_tokens_details":{"image_tokens":1,"text_tokens":1}},"web_search":{"num_requests":1}},"top_logprobs":1,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1,"cache_write_tokens_details":{"ttl_12h_tokens":1,"ttl_30m_tokens":1}},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(
            r#"[["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","1"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Responses()
        .PrepareRetrieve("fixture-response_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(
            r#"[["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","1"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/fixture-response_id%2F%2B",
        serde_json::from_str(
            r#"[["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","1"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedUploadsCancelRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","object":"upload","purpose":"fixture","status":"pending","file":{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Uploads()
        .Cancel("fixture-upload_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","object":"upload","purpose":"fixture","status":"pending","file":{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/fixture-upload_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Uploads()
        .PrepareCancel("fixture-upload_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/fixture-upload_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/fixture-upload_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedUploadsCompleteRoute() -> TestResult {
    let params: GenUploadsCompleteRequest =
        serde_json::from_str(r#"{"part_ids":["fixture"],"md5":"fixture"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","object":"upload","purpose":"fixture","status":"pending","file":{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .Uploads()
        .Complete("fixture-upload_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","object":"upload","purpose":"fixture","status":"pending","file":{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/fixture-upload_id%2F%2B/complete",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"part_ids":["fixture"],"md5":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .Uploads()
        .PrepareComplete("fixture-upload_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/fixture-upload_id%2F%2B/complete",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"part_ids":["fixture"],"md5":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads/fixture-upload_id%2F%2B/complete",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"part_ids":["fixture"],"md5":"fixture"}"#)?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedUploadsCreateRoute() -> TestResult {
    let params: GenUploadsCreateRequest = serde_json::from_str(
        r#"{"bytes":1,"filename":"fixture","mime_type":"fixture","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","object":"upload","purpose":"fixture","status":"pending","file":{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().Uploads().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","bytes":1,"created_at":1,"expires_at":1,"filename":"fixture","object":"upload","purpose":"fixture","status":"pending","file":{"id":"fixture","bytes":1,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"uploaded","expires_at":1,"status_details":"fixture"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"bytes":1,"filename":"fixture","mime_type":"fixture","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().Uploads().PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"bytes":1,"filename":"fixture","mime_type":"fixture","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/uploads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"bytes":1,"filename":"fixture","mime_type":"fixture","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":1}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#"null"#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresCreateRoute() -> TestResult {
    let params: GenVectorStoresCreateRequest = serde_json::from_str(
        r#"{"chunking_strategy":{"type":"auto"},"description":"fixture","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["fixture"],"metadata":{"fixture":"value"},"name":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().VectorStores().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chunking_strategy":{"type":"auto"},"description":"fixture","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["fixture"],"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .PrepareCreate(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chunking_strategy":{"type":"auto"},"description":"fixture","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["fixture"],"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"chunking_strategy":{"type":"auto"},"description":"fixture","expires_after":{"anchor":"last_active_at","days":1},"file_ids":["fixture"],"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"vector_store.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Delete("fixture-vector_store_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"vector_store.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .PrepareDelete("fixture-vector_store_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFileBatchesCancelRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .Cancel("fixture-vector_store_id/+", "fixture-batch_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareCancel("fixture-vector_store_id/+", "fixture-batch_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B/cancel",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFileBatchesCreateRoute() -> TestResult {
    let params: GenVectorStoresFileBatchesCreateRequest = serde_json::from_str(
        r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"},"file_ids":["fixture"],"files":[{"file_id":"fixture","attributes":{"fixture":{"fixture":true}},"chunking_strategy":{"fixture":true}}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .Create("fixture-vector_store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"},"file_ids":["fixture"],"files":[{"file_id":"fixture","attributes":{"fixture":{"fixture":true}},"chunking_strategy":{"fixture":true}}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareCreate("fixture-vector_store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"},"file_ids":["fixture"],"files":[{"file_id":"fixture","attributes":{"fixture":{"fixture":true}},"chunking_strategy":{"fixture":true}}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"},"file_ids":["fixture"],"files":[{"file_id":"fixture","attributes":{"fixture":{"fixture":true}},"chunking_strategy":{"fixture":true}}]}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFileBatchesListFilesRoute() -> TestResult {
    let params: GenVectorStoresFileBatchesListFilesRequest = serde_json::from_str(
        r#"{"after":"fixture","before":"fixture","filter":"in_progress","limit":1,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .ListFiles("fixture-vector_store_id/+", "fixture-batch_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B/files",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["filter","in_progress"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareListFiles("fixture-vector_store_id/+", "fixture-batch_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B/files",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["filter","in_progress"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B/files",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["filter","in_progress"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFileBatchesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .Retrieve("fixture-vector_store_id/+", "fixture-batch_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"object":"vector_store.files_batch","status":"in_progress","vector_store_id":"fixture"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .FileBatches()
        .PrepareRetrieve("fixture-vector_store_id/+", "fixture-batch_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/file_batches/fixture-batch_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFilesContentRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":[{"text":"fixture","type":"fixture"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Content("fixture-vector_store_id/+", "fixture-file_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"text":"fixture","type":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B/content",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareContent("fixture-vector_store_id/+", "fixture-file_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B/content",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B/content",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFilesCreateRoute() -> TestResult {
    let params: GenVectorStoresFilesCreateRequest = serde_json::from_str(
        r#"{"file_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Create("fixture-vector_store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"file_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareCreate("fixture-vector_store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"file_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"file_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"type":"auto"}}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFilesDeleteRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","deleted":true,"object":"vector_store.file.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Delete("fixture-vector_store_id/+", "fixture-file_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","deleted":true,"object":"vector_store.file.deleted"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareDelete("fixture-vector_store_id/+", "fixture-file_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFilesListRoute() -> TestResult {
    let params: GenVectorStoresFilesListRequest = serde_json::from_str(
        r#"{"after":"fixture","before":"fixture","filter":"in_progress","limit":1,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Files()
        .List("fixture-vector_store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["filter","in_progress"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareList("fixture-vector_store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["filter","in_progress"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["filter","in_progress"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFilesRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Retrieve("fixture-vector_store_id/+", "fixture-file_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .Files()
        .PrepareRetrieve("fixture-vector_store_id/+", "fixture-file_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresFilesUpdateRoute() -> TestResult {
    let params: GenVectorStoresFilesUpdateRequest =
        serde_json::from_str(r#"{"attributes":{"fixture":"fixture"}}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Update("fixture-vector_store_id/+", "fixture-file_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"last_error":{"code":"server_error","message":"fixture"},"object":"vector_store.file","status":"in_progress","usage_bytes":1,"vector_store_id":"fixture","attributes":{"fixture":"fixture"},"chunking_strategy":{"static":{"fixture":true},"type":"static"}}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"fixture":"fixture"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().VectorStores().Files().PrepareUpdate(
        "fixture-vector_store_id/+",
        "fixture-file_id/+",
        &params,
    )?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"fixture":"fixture"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/files/fixture-file_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"fixture":"fixture"}}"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresListRoute() -> TestResult {
    let params: GenVectorStoresListRequest =
        serde_json::from_str(r#"{"after":"fixture","before":"fixture","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}],"object":"list","has_more":false}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client.StrictStable().VectorStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}],"object":"list","has_more":false}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client.StrictStable().VectorStores().PrepareList(&params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(
            r#"[["after","fixture"],["before","fixture"],["limit","1"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresRetrieveRoute() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Retrieve("fixture-vector_store_id/+")
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .PrepareRetrieve("fixture-vector_store_id/+")?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresSearchRoute() -> TestResult {
    let params: GenVectorStoresSearchRequest = serde_json::from_str(
        r#"{"query":"fixture","filters":{"key":"fixture","type":"eq","value":{"fixture":true}},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0.5},"rewrite_query":true}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attributes":{"fixture":"fixture"},"content":[{"text":"fixture","type":"text"}],"file_id":"fixture","filename":"fixture","score":0.5}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Search("fixture-vector_store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"data":[{"attributes":{"fixture":"fixture"},"content":[{"text":"fixture","type":"text"}],"file_id":"fixture","filename":"fixture","score":0.5}],"object":"list"}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/search",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"query":"fixture","filters":{"key":"fixture","type":"eq","value":{"fixture":true}},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0.5},"rewrite_query":true}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .PrepareSearch("fixture-vector_store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/search",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"query":"fixture","filters":{"key":"fixture","type":"eq","value":{"fixture":true}},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0.5},"rewrite_query":true}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B/search",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"query":"fixture","filters":{"key":"fixture","type":"eq","value":{"fixture":true}},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0.5},"rewrite_query":true}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedVectorStoresUpdateRoute() -> TestResult {
    let params: GenVectorStoresUpdateRequest = serde_json::from_str(
        r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"fixture":"value"},"name":"fixture"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let actual = client
        .StrictStable()
        .VectorStores()
        .Update("fixture-vector_store_id/+", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(actual)?,
        serde_json::from_str::<Value>(
            r#"{"id":"fixture","created_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1}"#,
        )?,
    )?;
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let prepared = client
        .StrictStable()
        .VectorStores()
        .PrepareUpdate("fixture-vector_store_id/+", &params)?;
    let raw = prepared.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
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
    CheckAdvancedWire(
        mock.Finish()?,
        "POST",
        "/v1/vector_stores/fixture-vector_store_id%2F%2B",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_after":{"anchor":"last_active_at","days":1},"metadata":{"fixture":"value"},"name":"fixture"}"#,
        )?,
        serde_json::from_str::<Option<String>>(r#""assistants=v2""#)?,
        (
            "application/json",
            serde_json::from_str::<Option<String>>(r#"null"#)?,
        ),
    )?;
    Ok(())
}
