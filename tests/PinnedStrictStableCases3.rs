#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::StrictStableResources as StrictStable;
use openai::{IndexedList, IndexedPage};
use serde_json::Value;
#[tokio::test]
async fn PinnedStrictStable0B6B1C20D8ED306A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.list_events")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsListEventsRequest = serde_json::from_str(r#"{}"#)?;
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
async fn PinnedStrictStable16892BCF3D870B30() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation(
        "client.fine_tuning.checkpoints.permissions.create",
    )
    .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningCheckpointsPermissionsCreateRequest =
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Checkpoints()
        .Permissions()
        .Create("ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?,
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
        .PrepareCreate("ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<StrictStable::GenFineTuningCheckpointsPermissionCreateResponse> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?,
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
    let decoded: IndexedList<StrictStable::GenFineTuningCheckpointsPermissionCreateResponse> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","object":"checkpoint.permission","project_id":"fixture"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/checkpoints/ft%3Agpt-4.1-mini-2025-04-14%3Aorg%3Aweather%3AB7R9VjQd/permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?,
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
async fn PinnedStrictStable1E5CF951B17E8527() -> TestResult {
    let params: StrictStable::GenVectorStoresListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().VectorStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().VectorStores().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenVectorStore, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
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
    let decoded: IndexedPage<StrictStable::GenVectorStore, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable27B18C9C9216F1EE() -> TestResult {
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .StrictStable()
        .Responses()
        .Delete("resp_677efb5139a88190b512bc3fef8e535d")
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Responses()
        .PrepareDelete("resp_677efb5139a88190b512bc3fef8e535d")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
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
async fn PinnedStrictStable31EE4F1FF1330B54() -> TestResult {
    let params: StrictStable::GenVectorStoresFilesUpdateRequest =
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?;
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
        .Update("vs_abc123", "file-abc123", &params)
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
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().VectorStores().Files().PrepareUpdate(
        "vs_abc123",
        "file-abc123",
        &params,
    )?;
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
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?,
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
        "/v1/vector_stores/vs_abc123/files/file-abc123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable3FD6FA4EBC7CF5D5() -> TestResult {
    let params: StrictStable::GenFilesListRequest = serde_json::from_str(r#"{}"#)?;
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
        serde_json::from_str(r#"[]"#)?,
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
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable49D7F0C5E51E3FA4() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":[{"text":"fixture","type":"fixture"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .VectorStores()
        .Files()
        .Content("vs_abc123", "file-abc123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"text":"fixture","type":"fixture"}],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123/content",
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
        .PrepareContent("vs_abc123", "file-abc123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<StrictStable::GenVectorStoresFileContentResponse> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"text":"fixture","type":"fixture"}],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123/content",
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
    let decoded: IndexedList<StrictStable::GenVectorStoresFileContentResponse> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"text":"fixture","type":"fixture"}],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores/vs_abc123/files/file-abc123/content",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable59A6D985BDDE2701() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.checkpoints.list")
            .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningJobsCheckpointsListRequest =
        serde_json::from_str(r#"{}"#)?;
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
async fn PinnedStrictStable5E65D4190C69BF02() -> TestResult {
    let params: StrictStable::GenVectorStoresFilesListRequest = serde_json::from_str(r#"{}"#)?;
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
        "/v1/vector_stores/vector_store_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable6C21D7135328328B() -> TestResult {
    let params: StrictStable::GenResponsesInputItemsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Responses()
        .InputItems()
        .List("response_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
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
        .InputItems()
        .PrepareList("response_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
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
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable7D3B8528F418B03E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.jobs.pause")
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
        .Pause("ft-AF1WoRqd3aJAHsqc9NY7iL8F")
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/pause",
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
        .PreparePause("ft-AF1WoRqd3aJAHsqc9NY7iL8F")?;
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/pause",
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
        "/v1/fine_tuning/jobs/ft-AF1WoRqd3aJAHsqc9NY7iL8F/pause",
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
async fn PinnedStrictStable83E78D6341970D77() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"file"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().Files().Delete("file_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"file"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().Files().PrepareDelete("file_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFileDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"file"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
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
    let decoded: StrictStable::GenFileDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"file"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/files/file_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable8875DE62857CFA79() -> TestResult {
    let params: StrictStable::GenVectorStoresFileBatchesCreateRequest = serde_json::from_str(
        r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_ids":["string"],"files":[{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}]}"#,
    )?;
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
        serde_json::from_str(
            r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_ids":["string"],"files":[{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}]}"#,
        )?,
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
        serde_json::from_str(
            r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_ids":["string"],"files":[{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}]}"#,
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
        serde_json::from_str(
            r#"{"attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"},"file_ids":["string"],"files":[{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}]}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStable962E1877807DB0BC() -> TestResult {
    let params: StrictStable::GenImagesGenerateRequest = serde_json::from_str(
        r#"{"prompt":"A cute baby sea otter","background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"model":"gpt-image-2.6-flare","moderation":"low","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"medium","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","stream":false,"style":"vivid","svg":{"model":"x","reasoning":{"effort":"none"}},"user":"user-1234"}"#,
    )?;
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
        serde_json::from_str(
            r#"{"model":"gpt-image-2.6-flare","stream":false,"prompt":"A cute baby sea otter","background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"moderation":"low","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"medium","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","style":"vivid","svg":{"model":"x","reasoning":{"effort":"none"}},"user":"user-1234"}"#,
        )?,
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
        serde_json::from_str(
            r#"{"model":"gpt-image-2.6-flare","stream":false,"prompt":"A cute baby sea otter","background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"moderation":"low","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"medium","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","style":"vivid","svg":{"model":"x","reasoning":{"effort":"none"}},"user":"user-1234"}"#,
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
        serde_json::from_str(
            r#"{"model":"gpt-image-2.6-flare","stream":false,"prompt":"A cute baby sea otter","background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"moderation":"low","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"medium","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","style":"vivid","svg":{"model":"x","reasoning":{"effort":"none"}},"user":"user-1234"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableA57F2B1A5398D281() -> TestResult {
    let params: StrictStable::GenResponsesRetrieveRequest = serde_json::from_str(
        r#"{"include":["file_search_call.results"],"include_obfuscation":true,"starting_after":0,"stream":false}"#,
    )?;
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
        serde_json::from_str(
            r#"[["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","false"]]"#,
        )?,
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
        serde_json::from_str(
            r#"[["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","false"]]"#,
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
        serde_json::from_str(
            r#"[["include","file_search_call.results"],["include_obfuscation","true"],["starting_after","0"],["stream","false"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableAEF43915193DCA6F() -> TestResult {
    let params: StrictStable::GenVectorStoresListRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.StrictStable().VectorStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.StrictStable().VectorStores().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<StrictStable::GenVectorStore, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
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
    let decoded: IndexedPage<StrictStable::GenVectorStore, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","days":1},"expires_at":1,"file_counts":{"cancelled":1,"completed":1,"failed":1,"in_progress":1,"total":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"value"},"name":"fixture","object":"vector_store","status":"expired","usage_bytes":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vector_stores",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableBA8921AB2D6478A0() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.fine_tuning.alpha.graders.run")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningAlphaGradersRunRequest = serde_json::from_str(
        r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample"}"#,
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
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample"}"#,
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
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample"}"#,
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
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"},"model_sample":"model_sample"}"#,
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
async fn PinnedStrictStableC83FFAF166670583() -> TestResult {
    let params: StrictStable::GenResponsesInputItemsListRequest = serde_json::from_str(
        r#"{"after":"after","include":["file_search_call.results"],"limit":0,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .StrictStable()
        .Responses()
        .InputItems()
        .List("response_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .StrictStable()
        .Responses()
        .InputItems()
        .PrepareList("response_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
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
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableD0CDF51C7FFA813F() -> TestResult {
    let params: StrictStable::GenUploadsCreateRequest = serde_json::from_str(
        r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":3600}}"#,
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
            r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":3600}}"#,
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
            r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":3600}}"#,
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
            r#"{"bytes":0,"filename":"filename","mime_type":"mime_type","purpose":"assistants","expires_after":{"anchor":"created_at","seconds":3600}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableDAE637E981864C1A() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.fine_tuning.alpha.graders.validate")
            .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: StrictStable::GenFineTuningAlphaGradersValidateRequest = serde_json::from_str(
        r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .StrictStable()
        .FineTuning()
        .Alpha()
        .Graders()
        .Validate(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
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
        .PrepareValidate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: StrictStable::GenFineTuningAlphaGraderValidateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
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
    let decoded: StrictStable::GenFineTuningAlphaGraderValidateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"grader":{"input":"fixture","name":"fixture","operation":"eq","reference":"fixture","type":"string_check"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/fine_tuning/alpha/graders/validate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"grader":{"input":"input","name":"name","operation":"eq","reference":"reference","type":"string_check"}}"#,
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
async fn PinnedStrictStableDE94C7D5F1D44210() -> TestResult {
    let params: StrictStable::GenVectorStoresSearchRequest = serde_json::from_str(
        r#"{"query":"string","filters":{"key":"key","type":"eq","value":"string"},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0},"rewrite_query":true}"#,
    )?;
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
        serde_json::from_str(
            r#"{"query":"string","filters":{"key":"key","type":"eq","value":"string"},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0},"rewrite_query":true}"#,
        )?,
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
        serde_json::from_str(
            r#"{"query":"string","filters":{"key":"key","type":"eq","value":"string"},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0},"rewrite_query":true}"#,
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
        serde_json::from_str(
            r#"{"query":"string","filters":{"key":"key","type":"eq","value":"string"},"max_num_results":1,"ranking_options":{"ranker":"none","score_threshold":0},"rewrite_query":true}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableE918D87390525B78() -> TestResult {
    let params: StrictStable::GenVectorStoresFilesCreateRequest = serde_json::from_str(
        r#"{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}"#,
    )?;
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
        serde_json::from_str(
            r#"{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}"#,
        )?,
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
        serde_json::from_str(
            r#"{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}"#,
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
        serde_json::from_str(
            r#"{"file_id":"file_id","attributes":{"foo":"string"},"chunking_strategy":{"type":"auto"}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStableF8C7B287F716767A() -> TestResult {
    let params: StrictStable::GenModerationsCreateRequest =
        serde_json::from_str(r#"{"input":"...text to classify goes here..."}"#)?;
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
        serde_json::from_str(r#"{"input":"...text to classify goes here..."}"#)?,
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
        serde_json::from_str(r#"{"input":"...text to classify goes here..."}"#)?,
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
        serde_json::from_str(r#"{"input":"...text to classify goes here..."}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
