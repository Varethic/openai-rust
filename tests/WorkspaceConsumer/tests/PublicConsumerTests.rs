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

#[allow(deprecated)]
#[tokio::test]
async fn ExternalClientDefaultsAndDeprecationCallbackThroughPublicResource() -> TestResult {
    use openai::{Config, DefaultUpdate, Error};
    use std::sync::{Arc, Mutex};
    let mock =
        Mock::New(r#"{"id":"model-fixture","created":1,"object":"model","owned_by":"fixture"}"#)?;
    let observed = Arc::new(Mutex::new(Vec::new()));
    let capture = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| capture.lock().expect("observer lock").push(event));
    let client = mock.ClientWith(config)?.WithDefaults(
        DefaultUpdate::Merge(&[("x-client-option", "retained")]),
        DefaultUpdate::Merge(&[("client-query", "yes")]),
    )?;
    assert!(
        matches!(client.Files().RetrieveContent("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for \u{60}file_id\u{60} but received ''")
    );
    let expected = *openai::Deprecation::OperationDeprecation("client.files.retrieve_content")
        .ok_or("missing pinned notice")?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[expected]
    );
    let model = client.Models().Retrieve("model-fixture").await?;
    assert_eq!(model.id, "model-fixture");
    let record = mock.Finish()?;
    assert_eq!(record.target, "/v1/models/model-fixture?client-query=yes");
    assert_eq!(
        record.headers.get("x-client-option").map(String::as_str),
        Some("retained")
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[expected]
    );
    Ok(())
}

#[tokio::test]
async fn ExternalOwnedReaderUploadCompletesWithActualLoopbackParts() -> TestResult {
    use openai::{
        Client, Config, DefaultUpdate,
        Files::FilePurpose,
        Uploads::{ChunkUploadOptions, UploadCreateRequest},
    };
    use std::{
        io::Write,
        net::TcpListener,
        thread,
        time::{Duration, Instant},
    };
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let address = listener.local_addr()?;
    listener.set_nonblocking(true)?;
    let worker = thread::spawn(move || -> Result<Vec<IndexedSupport::Recorded>, String> {
        let mut requests = Vec::new();
        for body in [
            r#"{"id":"upload-external","object":"upload","bytes":3,"created_at":1,"expires_at":3600,"filename":"fixture.bin","purpose":"assistants","status":"pending"}"#,
            r#"{"id":"part-external","object":"upload.part","created_at":1,"upload_id":"upload-external"}"#,
            r#"{"id":"upload-external","object":"upload","bytes":3,"created_at":1,"expires_at":3600,"filename":"fixture.bin","purpose":"assistants","status":"completed"}"#,
        ] {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(5))
                    }
                    Err(_) => return Err("synthetic fixture accept failed".into()),
                }
            };
            requests.push(IndexedSupport::ReadRequest(&mut stream)?);
            stream
                .set_write_timeout(Some(Duration::from_secs(3)))
                .map_err(|e| e.to_string())?;
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body).map_err(|e|e.to_string())?;
            stream.flush().map_err(|e| e.to_string())?;
        }
        Ok(requests)
    });
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl(&format!("http://{address}/v1"))?
            .WithMaxRetries(0)?
            .WithDefaults(
                DefaultUpdate::Merge(&[("x-client-option", "yes")]),
                DefaultUpdate::Keep,
            )?,
    )?;
    let request = UploadCreateRequest::New(
        3,
        "fixture.bin",
        "application/octet-stream",
        FilePurpose::Assistants,
    );
    let result = client
        .Uploads()
        .UploadReaderChunked(
            &request,
            std::io::Cursor::new(vec![0, 255, 42]),
            3,
            ChunkUploadOptions {
                partSize: 3,
                maxParts: 1,
                md5: None,
            },
        )
        .await?;
    assert_eq!(result.id, "upload-external");
    assert_eq!(result.status, "completed");
    let records = worker
        .join()
        .map_err(|_| "fixture panicked")?
        .map_err(|e| -> Box<dyn std::error::Error> { e.into() })?;
    assert_eq!(records.len(), 3);
    for (r, path) in records.iter().zip([
        "/v1/uploads",
        "/v1/uploads/upload-external/parts",
        "/v1/uploads/upload-external/complete",
    ]) {
        assert_eq!(r.method, "POST");
        assert_eq!(r.target, path);
        assert_eq!(
            r.headers.get("x-client-option").map(String::as_str),
            Some("yes")
        );
    }
    assert!(records[1].body.windows(3).any(|p| p == [0, 255, 42]));
    assert_eq!(
        serde_json::from_slice::<Value>(&records[2].body)?,
        json!({"part_ids":["part-external"]})
    );
    Ok(())
}

#[tokio::test]
async fn ExternalStrictRawSourceValidationRetainsWireAndRejectsDuplicate() -> TestResult {
    use openai::{
        StrictStableResources::GenModel,
        WireContract::{
            PlanBodyValidation, ValidateIndexedPlanBody, ValidateRawRouteResponse, WireRawError,
            WireRawJsonFailure, WireValidation, WireValidationLimits,
        },
    };
    let limits = WireValidationLimits::default();
    let fixture = r#"{"id":"external","object":"model","created":1,"owned_by":"fixture","future":{"nested":null}}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let plan = client.StrictStable().Models().PrepareRetrieve("external")?;
    assert!(matches!(
        ValidateIndexedPlanBody("client.models.retrieve", &plan, limits)?,
        PlanBodyValidation::Absent
    ));
    let raw = plan.SendRaw(&client).await?;
    let result = ValidateRawRouteResponse::<GenModel>("client.models.retrieve", &raw, limits)?;
    assert_eq!(result.validation, WireValidation::Complete);
    assert_eq!(result.value.id, "external");
    assert_eq!(
        result.value.additional.get("future"),
        Some(&json!({"nested":null}))
    );
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(mock.Finish()?.target, "/v1/models/external");

    let duplicate =
        r#"{"id":"external","id":"other","object":"model","created":1,"owned_by":"fixture"}"#;
    let mock = Mock::New(duplicate)?;
    let client = mock.Client()?;
    let raw = plan.SendRaw(&client).await?;
    assert!(matches!(
        ValidateRawRouteResponse::<GenModel>("client.models.retrieve", &raw, limits),
        Err(WireRawError::Json(WireRawJsonFailure::DuplicateMember))
    ));
    assert_eq!(raw.Body(), duplicate.as_bytes());
    assert_eq!(mock.Finish()?.target, "/v1/models/external");
    Ok(())
}

#[tokio::test]
async fn ExternalCanonicalItemOpaquePageThroughPublicResource() -> TestResult {
    use openai::{
        BetaPublic1Types::PublicBetaAgentSessionItem,
        CanonicalItems::AgentSessionOpaqueItemPage,
        ExtraResources::GenBetaAgentsSessionsTurnsItemsListRequest,
        WireContract::{ValidateRawRouteResponse, WireValidation, WireValidationLimits},
    };
    let wire = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true,"last_id":"cursor-external"}"#;
    let mock = Mock::New(wire)?;
    let client = mock.Client()?;
    let params: GenBetaAgentsSessionsTurnsItemsListRequest = serde_json::from_str("{}")?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .PrepareListCanonical("session_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    let validated = ValidateRawRouteResponse::<AgentSessionOpaqueItemPage>(
        "client.beta.agents.sessions.turns.items.list",
        &raw,
        WireValidationLimits::default(),
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    assert_eq!(validated.value.data.len(), 1);
    assert!(matches!(
        &validated.value.data[0],
        PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(
        validated.value.NextAfter()?.as_deref(),
        Some("cursor-external")
    );
    assert!(Contains(
        &serde_json::to_value(validated.value)?,
        &serde_json::from_str(wire)?
    ));
    assert_eq!(raw.Body(), wire.as_bytes());
    let request = mock.Finish()?;
    assert_eq!(
        request.target,
        "/v1/agents/sessions/session_id/turns/turn_id/items"
    );
    assert_eq!(
        request.headers.get("openai-beta").map(String::as_str),
        Some("agents=v1")
    );
    Ok(())
}

#[tokio::test]
async fn ExternalOwnedJsonCallSummaryAndFallibleObserver() -> TestResult {
    use openai::{
        Models::ModelPage,
        RequestOptions,
        RetryObservation::{CallFinishedEvent, CallObservers, CallOutcome, RetryDecision},
    };
    let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::<CallFinishedEvent>::new()));
    let copy = events.clone();
    let callbacks = CallObservers::New()
        .WithTryRetry(|_| Ok::<_, &str>(RetryDecision::Continue))
        .WithTryFinished(move |event| {
            copy.lock().unwrap().push(event.clone());
            Err::<(), _>("synthetic diagnostic refusal")
        });
    let mock = Mock::New(r#"{"object":"list","data":[]}"#)?;
    let client = mock.Client()?.WithCallObservers(callbacks);
    let mut stream = client
        .OpenRawWithOptions(
            reqwest::Method::GET,
            "models",
            &[],
            None,
            &RequestOptions::New(),
        )
        .await?;
    let summary = stream.CallSummary().ok_or("missing call summary")?.clone();
    assert_eq!(
        (summary.outcome, summary.attemptsSent, summary.retriesSent),
        (CallOutcome::Success, 1, 0)
    );
    assert_eq!(
        events.lock().unwrap().as_slice(),
        std::slice::from_ref(&summary)
    );
    assert_eq!(stream.BytesRead(), 0);
    assert!(!stream.IsClosed());
    let page = stream.ReadJson::<ModelPage>(4096).await?;
    assert!(page.data.is_empty());
    assert!(stream.IsClosed());
    assert_eq!(stream.CallSummary(), Some(&summary));
    assert_eq!(events.lock().unwrap().len(), 1);
    let actual = mock.Finish()?;
    assert_eq!(
        (actual.method.as_str(), actual.target.as_str()),
        ("GET", "/v1/models")
    );
    Ok(())
}
#[tokio::test]
async fn ExternalEmbeddingRawParserPreservesWireAndNormalizesDefault() -> TestResult {
    use openai::Embeddings::{EmbeddingCreateRequest, EmbeddingDecodeMode};
    let wire = r#"{"data":[{"embedding":"AAAAPgAAIMAAAHBA","index":0,"object":"embedding"}],"model":"external","object":"list","usage":{"prompt_tokens":1,"total_tokens":1}}"#;
    let mock = Mock::New(wire)?;
    let client = mock.Client()?;
    let request = EmbeddingCreateRequest::New("external", "fixture");
    let raw = client.Embeddings().CreateRawParsed(&request).await?;
    assert_eq!(raw.Raw().Body(), wire.as_bytes());
    let mut response = raw.Parse()?;
    assert_eq!(
        response.data[0].embedding.ToFloats()?,
        vec![0.125, -2.5, 3.75]
    );
    let data = response.data.as_ptr();
    response.NormalizeInPlace(EmbeddingDecodeMode::Default)?;
    assert_eq!(response.data.as_ptr(), data);
    assert_eq!(
        serde_json::to_value(&response.data[0].embedding)?,
        json!([0.125, -2.5, 3.75])
    );
    assert_eq!(raw.Raw().Body(), wire.as_bytes());
    let actual = mock.Finish()?;
    assert_eq!(
        (actual.method.as_str(), actual.target.as_str()),
        ("POST", "/v1/embeddings")
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&actual.body)?,
        json!({"model":"external","input":"fixture","encoding_format":"base64"})
    );
    Ok(())
}

#[tokio::test]
async fn ExternalManagedSparseChatAndExplicitRateLimitScope() -> TestResult {
    use openai::{
        Chat::ChatCompletionCreateRequest, ChatStreamEvents::ChatStreamEvent, RateLimitBudget,
        RequestOptions, Structured::SchemaLimits,
    };
    use std::time::Duration;
    let roleOnly = json!({"id":"external","object":"chat.completion.chunk","created":0,"model":"test","choices":[{"index":0,"delta":{"role":"assistant"},"finish_reason":null}]});
    let finalChunk = json!({"id":"external","object":"chat.completion.chunk","created":0,"model":"test","choices":[{"index":1,"delta":{"role":"assistant","content":"ok"},"finish_reason":"stop"}]});
    let wire = format!("data: {roleOnly}\n\ndata: {finalChunk}\n\ndata: [DONE]\n\n");
    let mock = Mock::Sse(&wire)?;
    let scoped = mock
        .Client()?
        .WithRateLimitBudget(RateLimitBudget::New(Duration::ZERO, Some(1024))?);
    let request = ChatCompletionCreateRequest::New("test", vec![]);
    let mut stream = scoped
        .ChatCompletions()
        .StreamTools(&request, SchemaLimits::default(), RequestOptions::New())
        .await?
        .AllowSparseTerminalChoices()
        .IntoEvents()?;
    let batch = stream.NextBatch().await?.ok_or("missing role event")?;
    let ChatStreamEvent::Chunk(update) = &batch[0] else {
        return Err("expected source chunk event".into());
    };
    assert_eq!(update.raw, roleOnly);
    let terminal = stream.CollectAvailable().await?;
    assert_eq!(terminal.unfinishedChoiceIndices, vec![0]);
    assert_eq!(terminal.raw["choices"][0]["message"]["role"], "assistant");
    assert_eq!(terminal.complete.completion.choices[0].index, 1);
    assert_eq!(
        terminal.complete.completion.choices[0]
            .message
            .content
            .as_deref(),
        Some("ok")
    );
    let actual = mock.Finish()?;
    assert_eq!(actual.target, "/v1/chat/completions");
    assert_eq!(
        serde_json::from_slice::<Value>(&actual.body)?["stream"],
        true
    );
    Ok(())
}
#[tokio::test]
async fn ExternalNativeSocketUsesScopedHandshakeAndOwnsClose() -> TestResult {
    use futures_util::{SinkExt, StreamExt};
    use openai::{
        Client, Config,
        Socket::{SocketOptions, SocketTarget},
    };
    use tokio::{
        net::TcpListener,
        time::{Duration, timeout},
    };
    use tokio_tungstenite::{
        accept_hdr_async,
        tungstenite::{
            Message,
            handshake::server::{Request, Response},
        },
    };
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let endpoint = format!("http://{}/v1", listener.local_addr()?);
    let server = tokio::spawn(async move {
        let (tcp, _) = timeout(Duration::from_secs(3), listener.accept())
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let mut ws = accept_hdr_async(tcp, |request: &Request, reply: Response| {
            assert_eq!(request.uri().path(), "/v1/responses");
            assert_eq!(
                request.headers()["authorization"],
                "Bearer synthetic-consumer"
            );
            Ok(reply)
        })
        .await
        .map_err(|e| e.to_string())?;
        ws.send(Message::Text(r#"{"type":"synthetic.completed"}"#.into()))
            .await
            .map_err(|e| e.to_string())?;
        let done = timeout(Duration::from_secs(3), ws.next())
            .await
            .map_err(|e| e.to_string())?
            .ok_or("missing close")?
            .map_err(|e| e.to_string())?;
        if !matches!(done, Message::Close(_)) {
            return Err("expected close".to_string());
        }
        Ok::<(), String>(())
    });
    let client = Client::New(Config::New("synthetic-consumer")?.WithBaseUrl(&endpoint)?)?;
    let mut socket = client
        .ConnectSocket(
            SocketTarget::Responses,
            SocketOptions::New().WithTimeout(Duration::from_secs(3))?,
        )
        .await?;
    assert_eq!(
        socket.NextJson::<Value>().await?,
        Some(json!({"type":"synthetic.completed"}))
    );
    socket.Close().await?;
    server.await??;
    Ok(())
}

#[tokio::test]
async fn ExternalOwnedIndexedItemsAndExtraQueryThroughPublicResource() -> TestResult {
    use openai::{IndexedResources::GenConversationsItemsListRequest, RequestOptions};
    let wire = r#"{"object":"list","data":[{"id":"item-external","type":"message","content":[],"role":"user","status":"completed"}],"last_id":"unused-terminal","has_more":false}"#;
    let mock = Mock::New(wire)?;
    let client = mock.Client()?;
    let request: GenConversationsItemsListRequest =
        serde_json::from_value(json!({"limit":1,"order":"asc","after":"prepared"}))?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareListCanonical("conv_external", &request)?
        .WithOptions(RequestOptions::New().WithExtraQuery(&[("after", "actual")])?);
    let mut items = plan.Items(&client, 2)?;
    assert_eq!(
        serde_json::to_value(items.Next().await?.ok_or("missing item")?)?["id"],
        "item-external"
    );
    assert_eq!(items.PagesRead(), 1);
    assert!(items.Next().await?.is_none());
    assert!(items.IsFinished());
    let call = mock.Finish()?;
    let uri = reqwest::Url::parse(&format!("http://127.0.0.1{}", call.target))?;
    assert_eq!(uri.path(), "/v1/conversations/conv_external/items");
    let query: std::collections::BTreeMap<_, _> = uri.query_pairs().into_owned().collect();
    assert_eq!(query.get("after").map(String::as_str), Some("actual"));
    assert_eq!(query.get("limit").map(String::as_str), Some("1"));
    assert_eq!(query.get("order").map(String::as_str), Some("asc"));
    assert_eq!(query.len(), 3);
    Ok(())
}
#[tokio::test]
async fn ExternalRawModelRecordAndEffectiveJsonQueryPreserveOriginal() -> TestResult {
    use openai::{
        RequestOptions,
        WireContract::WireValidationLimits,
        WireModels::{
            WireAliasPlan, WireAliasRecord, WireFieldAlias, WireModelRecord, WirePresence,
        },
    };
    #[derive(serde::Deserialize, serde::Serialize)]
    struct Model {
        #[serde(rename = "wireCount")]
        count: i64,
    }
    let response = br#"{"wireCount":3,"wire_count":2,"extra":null}"#;
    let mock = Mock::New(std::str::from_utf8(response)?)?;
    let client = mock.Client()?;
    let original = json!({"model":"fixture","extra":1});
    let opt = RequestOptions::New()
        .WithExtraJson(json!({"extra":null}))?
        .WithExtraQuery(&[("filter", "first"), ("filter", "second")])?;
    let raw = client
        .RequestRawWithOptions(
            reqwest::Method::POST,
            "fixture",
            &[("filter", "old")],
            Some(&original),
            &opt,
        )
        .await?;
    let aliases = WireAliasPlan::New(vec![WireAliasRecord {
        pointer: String::new(),
        acceptAttributeName: true,
        fields: vec![WireFieldAlias {
            attribute: "wire_count".into(),
            wire: "wireCount".into(),
        }],
    }])?;
    let record =
        WireModelRecord::<Model>::FromBytes(raw.Body(), &aliases, WireValidationLimits::default())?;
    assert_eq!(record.OriginalBytes(), Some(response.as_slice()));
    assert_eq!(
        record.Typed().map_err(|_| "typed projection failed")?.count,
        3
    );
    assert_eq!(record.TypedWire()?, json!({"wireCount":3}));
    assert!(matches!(record.Presence("/extra"), WirePresence::Null));
    assert_eq!(record.Raw()["wire_count"], 2);
    assert!(record.EffectiveWire().get("wire_count").is_none());
    let call = mock.Finish()?;
    assert_eq!(call.target, "/v1/fixture?filter=first&filter=second");
    assert_eq!(
        serde_json::from_slice::<Value>(&call.body)?,
        json!({"model":"fixture","extra":null})
    );
    assert_eq!(original["extra"], 1);
    Ok(())
}
