#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::Files::FileData;
use openai::Models::Optional;
use openai::SpecialResources::VideoCreateRequest;
use openai::VectorStores::*;
use openai::Workflows::*;
use openai::{Client, Config, Error, RequestOptions, TransportKind};
use serde_json::{Value, json};
use std::{
    io::Write,
    net::{TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};

type Records = Vec<Recorded>;
struct Reply {
    status: &'static str,
    mime: &'static str,
    body: String,
    hint: Option<u64>,
    delay: Duration,
}
impl Reply {
    fn Json(body: Value) -> Self {
        Self {
            status: "200 OK",
            mime: "application/json",
            body: body.to_string(),
            hint: None,
            delay: Duration::ZERO,
        }
    }
    fn Hint(mut self, ms: u64) -> Self {
        self.hint = Some(ms);
        self
    }
}
struct Sequence {
    url: String,
    worker: thread::JoinHandle<Result<Records, String>>,
}
fn Accept(listener: &TcpListener) -> Result<TcpStream, String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        match listener.accept() {
            Ok((socket, _)) => return Ok(socket),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline => {
                thread::sleep(Duration::from_millis(1))
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}
fn Respond(socket: &mut TcpStream, reply: &Reply) -> Result<(), String> {
    socket
        .set_write_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    thread::sleep(reply.delay);
    let hint = reply
        .hint
        .map_or(String::new(), |v| format!("openai-poll-after-ms: {v}\r\n"));
    write!(
        socket,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n{}",
        reply.status,
        reply.mime,
        reply.body.len(),
        hint,
        reply.body
    )
    .map_err(|e| e.to_string())?;
    socket.flush().map_err(|e| e.to_string())
}
impl Sequence {
    fn New(
        replies: Vec<Reply>,
        concurrentPrefix: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let worker = thread::spawn(move || {
            let mut records = vec![];
            let mut sockets = vec![];
            for _ in 0..concurrentPrefix {
                let mut socket = Accept(&listener)?;
                let record = ReadRequest(&mut socket)?;
                let body = String::from_utf8_lossy(&record.body);
                let slot = if body.contains("filename=\"one.bin\"") {
                    0
                } else if body.contains("filename=\"two.bin\"") {
                    1
                } else {
                    return Err("Unknown concurrent fixture file".into());
                };
                let reply = replies.get(slot).ok_or("Missing concurrent response")?;
                records.push(record);
                sockets.push((socket, reply));
            }
            // No first upload reply until every prefix request arrived. A
            // sequential implementation cannot pass this fixture.
            for (socket, reply) in &mut sockets {
                Respond(socket, reply)?;
            }
            drop(sockets);
            for reply in replies.iter().skip(concurrentPrefix) {
                let mut socket = Accept(&listener)?;
                records.push(ReadRequest(&mut socket)?);
                Respond(&mut socket, reply)?;
            }
            Ok(records)
        });
        Ok(Self {
            url: format!("http://{address}/v1"),
            worker,
        })
    }
    fn Client(&self) -> Result<Client, Error> {
        Client::New(
            Config::New("fixture")?
                .WithBaseUrl(&self.url)?
                .WithMaxRetries(0)?,
        )
    }
    fn Finish(self) -> Result<Records, Box<dyn std::error::Error>> {
        self.worker
            .join()
            .map_err(|_| "Fixture worker panicked")?
            .map_err(Into::into)
    }
}
fn File(id: &str) -> Value {
    json!({"id":id,"bytes":3,"created_at":1,"filename":"fixture","object":"file","purpose":"assistants","status":"processed"})
}
fn VectorFile(id: &str, status: &str) -> Value {
    json!({"id":id,"object":"vector_store.file","created_at":1,"vector_store_id":"store","status":status,"usage_bytes":3})
}
fn Batch(id: &str, count: u64) -> Value {
    json!({"id":id,"object":"vector_store.files_batch","created_at":1,"vector_store_id":"store","status":"completed","file_counts":{"cancelled":0,"completed":1,"failed":0,"in_progress":count,"total":2}})
}
fn Video(id: &str, status: &str) -> Value {
    json!({"id":id,"object":"video","created_at":1,"model":"sora-2","progress":1,"seconds":"4","size":"720x1280","status":status})
}
fn CheckPoll(record: &Recorded, path: &str, custom: Option<&str>) {
    assert_eq!(record.method, "GET");
    assert_eq!(record.target, path);
    assert_eq!(
        record
            .headers
            .get("x-stainless-poll-helper")
            .map(String::as_str),
        Some("true")
    );
    assert_eq!(
        record
            .headers
            .get("x-stainless-custom-poll-interval")
            .map(String::as_str),
        custom
    );
}
fn CheckAttach(record: &Recorded, path: &str, expected: Value) -> TestResult {
    assert_eq!(record.method, "POST");
    assert_eq!(record.target, path);
    assert_eq!(serde_json::from_slice::<Value>(&record.body)?, expected);
    assert!(!record.headers.contains_key("x-stainless-poll-helper"));
    Ok(())
}
fn Poll() -> PollOptions {
    PollOptions {
        interval: Some(Duration::ZERO),
        maxWait: Some(Duration::from_secs(1)),
        maxAttempts: 10,
    }
}
fn UploadBytes(name: &str) -> FileData {
    FileData::New(name, b"abc".to_vec())
}
fn CheckUpload(record: &Recorded) {
    assert_eq!(record.method, "POST");
    assert_eq!(record.target, "/v1/files");
    let body = String::from_utf8_lossy(&record.body);
    assert!(
        body.contains("name=\"purpose\"") && body.contains("assistants") && body.contains("abc")
    );
}
#[tokio::test]
async fn PinnedVectorFilePollLatchesFirstHintAndTerminal() {
    let fixture = Sequence::New(
        vec![
            Reply::Json(VectorFile("file", "in_progress")).Hint(0),
            Reply::Json(VectorFile("file", "in_progress")).Hint(5000),
            Reply::Json(VectorFile("file", "failed")),
        ],
        0,
    )
    .unwrap();
    let client = fixture.Client().unwrap();
    let options = PollOptions {
        interval: None,
        maxWait: Some(Duration::from_millis(400)),
        maxAttempts: 5,
    };
    let result = client
        .VectorStores()
        .Files()
        .Poll("store", "file", options)
        .await
        .unwrap();
    assert_eq!(result.status, "failed");
    let records = fixture.Finish().unwrap();
    assert_eq!(records.len(), 3);
    for record in records {
        CheckPoll(&record, "/v1/vector_stores/store/files/file", None);
    }
}
#[tokio::test]
async fn PinnedVectorCreateAndPollStageOptionsAndZeroDeadline() -> TestResult {
    let fixture = Sequence::New(
        vec![
            Reply::Json(VectorFile("file", "in_progress")),
            Reply::Json(VectorFile("file", "completed")),
        ],
        0,
    )?;
    let client = fixture.Client()?;
    let options = RequestOptions::New().WithHeader("X-Fixture-Create", "only-create")?;
    let request = VectorFileCreateRequest::New("file");
    let result = client
        .VectorStores()
        .Files()
        .CreateAndPollWithOptions("store", &request, Poll(), &options)
        .await?;
    assert_eq!(result.status, "completed");
    let records = fixture.Finish()?;
    CheckAttach(
        &records[0],
        "/v1/vector_stores/store/files",
        json!({"file_id":"file"}),
    )?;
    assert_eq!(
        records[0]
            .headers
            .get("x-fixture-create")
            .map(String::as_str),
        Some("only-create")
    );
    assert!(!records[1].headers.contains_key("x-fixture-create"));
    CheckPoll(&records[1], "/v1/vector_stores/store/files/file", Some("0"));
    let fixture = Sequence::New(vec![Reply::Json(VectorFile("file", "in_progress"))], 0)?;
    let client = fixture.Client()?;
    let zero = PollOptions {
        maxWait: Some(Duration::ZERO),
        ..Poll()
    };
    assert!(matches!(
        client
            .VectorStores()
            .Files()
            .CreateAndPoll("store", &request, zero)
            .await,
        Err(Error::Transport(TransportKind::Timeout))
    ));
    assert_eq!(fixture.Finish()?.len(), 1);
    Ok(())
}
#[tokio::test]
async fn PinnedVectorUploadUsesAssistantsAndNoPolling() -> TestResult {
    let fixture = Sequence::New(
        vec![
            Reply::Json(File("uploaded")),
            Reply::Json(VectorFile("uploaded", "in_progress")),
        ],
        0,
    )?;
    let client = fixture.Client()?;
    let actual = client
        .VectorStores()
        .Files()
        .Upload("store", UploadBytes("a.bin"), Some(ChunkingStrategy::Auto))
        .await?;
    assert_eq!(actual.id, "uploaded");
    let records = fixture.Finish()?;
    assert_eq!(records.len(), 2);
    CheckUpload(&records[0]);
    CheckAttach(
        &records[1],
        "/v1/vector_stores/store/files",
        json!({"file_id":"uploaded","chunking_strategy":{"type":"auto"}}),
    )
}
#[tokio::test]
async fn PinnedVectorUploadAndPollAttributesAndPartialFailure() -> TestResult {
    let fixture = Sequence::New(
        vec![
            Reply::Json(File("uploaded")),
            Reply::Json(VectorFile("uploaded", "in_progress")),
            Reply::Json(VectorFile("uploaded", "completed")),
        ],
        0,
    )?;
    let client = fixture.Client()?;
    let p = VectorUploadAndPollRequest {
        file: UploadBytes("a.bin"),
        attributes: Optional::Null,
        chunkingStrategy: None,
    };
    assert_eq!(
        client
            .VectorStores()
            .Files()
            .UploadAndPoll("store", p, Poll())
            .await?
            .status,
        "completed"
    );
    let records = fixture.Finish()?;
    CheckUpload(&records[0]);
    CheckAttach(
        &records[1],
        "/v1/vector_stores/store/files",
        json!({"file_id":"uploaded","attributes":null}),
    )?;
    CheckPoll(
        &records[2],
        "/v1/vector_stores/store/files/uploaded",
        Some("0"),
    );
    let bad = Reply {
        status: "400 Bad Request",
        mime: "application/json",
        body: "{\"error\":{\"message\":\"fixture\"}}".into(),
        hint: None,
        delay: Duration::ZERO,
    };
    let fixture = Sequence::New(vec![Reply::Json(File("uploaded")), bad], 0)?;
    let client = fixture.Client()?;
    let error = client
        .VectorStores()
        .Files()
        .Upload("store", UploadBytes("a.bin"), None)
        .await
        .unwrap_err();
    assert_eq!(error.stage, VectorWorkflowStage::Attach);
    assert_eq!(error.confirmedFileIds, ["uploaded"]);
    assert_eq!(fixture.Finish()?.len(), 2);
    Ok(())
}
#[tokio::test]
async fn PinnedVectorBatchCountPollingAndReturnedId() -> TestResult {
    let fixture = Sequence::New(
        vec![
            Reply::Json(Batch("batch", 2)),
            Reply::Json(Batch("batch", 1)),
            Reply::Json(Batch("batch", 0)),
        ],
        0,
    )?;
    let client = fixture.Client()?;
    let request = VectorFileBatchCreateRequest {
        fileIds: Some(vec!["file".into()]),
        ..Default::default()
    };
    let createOptions = RequestOptions::New().WithHeader("X-Fixture-Create", "only-batch")?;
    let result = client
        .VectorStores()
        .FileBatches()
        .CreateAndPollWithOptions("store", &request, Poll(), &createOptions)
        .await?;
    assert_eq!(result.fileCounts.inProgress, 0);
    let records = fixture.Finish()?;
    CheckAttach(
        &records[0],
        "/v1/vector_stores/store/file_batches",
        json!({"file_ids":["file"]}),
    )?;
    assert_eq!(
        records[0]
            .headers
            .get("x-fixture-create")
            .map(String::as_str),
        Some("only-batch")
    );
    assert!(!records[1].headers.contains_key("x-fixture-create"));
    CheckPoll(
        &records[1],
        "/v1/vector_stores/store/file_batches/batch",
        Some("0"),
    );
    CheckPoll(
        &records[2],
        "/v1/vector_stores/store/file_batches/batch",
        Some("0"),
    );
    let fixture = Sequence::New(vec![Reply::Json(Batch("batch", 0))], 0)?;
    let client = fixture.Client()?;
    assert_eq!(
        client
            .VectorStores()
            .FileBatches()
            .Poll("store", "batch", Poll())
            .await?
            .id,
        "batch"
    );
    CheckPoll(
        &fixture.Finish()?[0],
        "/v1/vector_stores/store/file_batches/batch",
        Some("0"),
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBatchActuallyOverlapsUploadsThenAttachesOrRetainsSuccesses() -> TestResult {
    let fixture = Sequence::New(
        vec![
            Reply::Json(File("one")),
            Reply::Json(File("two")),
            Reply::Json(Batch("batch", 1)),
            Reply::Json(Batch("batch", 0)),
        ],
        2,
    )?;
    let client = fixture.Client()?;
    let request = VectorBatchUploadRequest {
        files: vec![UploadBytes("one.bin"), UploadBytes("two.bin")],
        existingFileIds: vec!["existing".into()],
        maxConcurrency: 2,
        chunkingStrategy: Some(ChunkingStrategy::Auto),
    };
    let result = client
        .VectorStores()
        .FileBatches()
        .UploadAndPoll("store", request, Poll())
        .await?;
    assert_eq!(result.id, "batch");
    let records = fixture.Finish()?;
    CheckUpload(&records[0]);
    CheckUpload(&records[1]);
    assert_eq!(records[2].target, "/v1/vector_stores/store/file_batches");
    let body: Value = serde_json::from_slice(&records[2].body)?;
    let ids = body["file_ids"].as_array().ok_or("Missing file_ids")?;
    assert_eq!(ids, &vec![json!("existing"), json!("one"), json!("two")]);
    assert_eq!(body["chunking_strategy"], json!({"type":"auto"}));
    CheckPoll(
        &records[3],
        "/v1/vector_stores/store/file_batches/batch",
        Some("0"),
    );
    let bad = Reply {
        status: "400 Bad Request",
        mime: "application/json",
        body: "{\"error\":{\"message\":\"fixture\"}}".into(),
        hint: None,
        delay: Duration::ZERO,
    };
    let fixture = Sequence::New(vec![Reply::Json(File("one")), bad], 2)?;
    let client = fixture.Client()?;
    let request = VectorBatchUploadRequest {
        files: vec![UploadBytes("one.bin"), UploadBytes("two.bin")],
        existingFileIds: vec![],
        maxConcurrency: 2,
        chunkingStrategy: None,
    };
    let failure = client
        .VectorStores()
        .FileBatches()
        .UploadAndPoll("store", request, Poll())
        .await
        .unwrap_err();
    assert_eq!(failure.stage, VectorWorkflowStage::Upload);
    assert_eq!(failure.confirmedFileIds, ["one"]);
    assert_eq!(fixture.Finish()?.len(), 2);
    Ok(())
}
#[tokio::test]
async fn PinnedVideoPollAndCreateAndPollStages() -> TestResult {
    let fixture = Sequence::New(
        vec![
            Reply::Json(Video("video", "queued")).Hint(0),
            Reply::Json(Video("video", "in_progress")).Hint(5000),
            Reply::Json(Video("video", "completed")),
        ],
        0,
    )?;
    let client = fixture.Client()?;
    let options = PollOptions {
        interval: None,
        ..Poll()
    };
    assert_eq!(client.Videos().Poll("video", options).await?.id, "video");
    for record in fixture.Finish()? {
        CheckPoll(&record, "/v1/videos/video", None);
    }
    let fixture = Sequence::New(
        vec![
            Reply::Json(Video("created", "queued")),
            Reply::Json(Video("created", "failed")),
        ],
        0,
    )?;
    let client = fixture.Client()?;
    let request = VideoCreateRequest {
        prompt: "fixture".into(),
        inputReference: None,
        model: None,
        seconds: None,
        size: None,
    };
    let video = client
        .Videos()
        .CreateAndPollWithOptions(
            &request,
            Poll(),
            RequestOptions::New().WithHeader("X-Fixture-Create", "only-create")?,
        )
        .await?;
    assert_eq!(video.id, "created");
    let records = fixture.Finish()?;
    assert_eq!(records[0].target, "/v1/videos");
    assert_eq!(
        records[0]
            .headers
            .get("x-fixture-create")
            .map(String::as_str),
        Some("only-create")
    );
    CheckPoll(&records[1], "/v1/videos/created", Some("0"));
    assert!(!records[1].headers.contains_key("x-fixture-create"));
    Ok(())
}
#[tokio::test]
async fn WorkflowInvalidOptionsCauseNoDispatch() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let poll = PollOptions {
        maxAttempts: 0,
        ..Poll()
    };
    assert!(matches!(
        client
            .VectorStores()
            .Files()
            .CreateAndPoll("store", &VectorFileCreateRequest::New("file"), poll)
            .await,
        Err(Error::InvalidRequest(_))
    ));
    let zero = PollOptions {
        maxWait: Some(Duration::ZERO),
        ..Poll()
    };
    assert!(matches!(
        client
            .VectorStores()
            .Files()
            .Poll("vs-synthetic", "file-synthetic", zero)
            .await,
        Err(Error::Transport(TransportKind::Timeout))
    ));
    Ok(())
}

#[tokio::test]
async fn PollDeadlineDoesNotDiscardTerminalInFlightResult() -> TestResult {
    let deadline = PollOptions {
        maxWait: Some(Duration::from_millis(50)),
        ..Poll()
    };
    for status in ["completed", "cancelled", "failed"] {
        let mut source = VectorFile("file-synthetic", status);
        source["vector_store_id"] = json!("vs-synthetic");
        let mut terminal = Reply::Json(source);
        terminal.delay = Duration::from_millis(100);
        let fixture = Sequence::New(vec![terminal], 0)?;
        let client = fixture.Client()?;
        let result = client
            .VectorStores()
            .Files()
            .Poll("vs-synthetic", "file-synthetic", deadline)
            .await?;
        assert_eq!(result.status, status);
        assert_eq!(result.id, "file-synthetic");
        assert_eq!(fixture.Finish()?.len(), 1);
    }
    let mut pending = Reply::Json(VectorFile("file", "in_progress"));
    pending.delay = Duration::from_millis(100);
    let fixture = Sequence::New(vec![pending], 0)?;
    let client = fixture.Client()?;
    assert!(matches!(
        client
            .VectorStores()
            .Files()
            .Poll("store", "file", deadline)
            .await,
        Err(Error::Transport(TransportKind::Timeout))
    ));
    assert_eq!(fixture.Finish()?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn PollDeadlineBeginsAfterUploadAndAttachmentAndCapsNextSleep() -> TestResult {
    let deadline = PollOptions {
        maxWait: Some(Duration::from_millis(50)),
        ..Poll()
    };
    let mut attached = Reply::Json(VectorFile("file", "in_progress"));
    attached.delay = Duration::from_millis(100);
    let fixture = Sequence::New(
        vec![attached, Reply::Json(VectorFile("file", "completed"))],
        0,
    )?;
    let client = fixture.Client()?;
    let result = client
        .VectorStores()
        .Files()
        .CreateAndPoll("store", &VectorFileCreateRequest::New("file"), deadline)
        .await?;
    assert_eq!(result.id, "file");
    assert_eq!(fixture.Finish()?.len(), 2);
    let mut upload = Reply::Json(File("uploaded"));
    upload.delay = Duration::from_millis(100);
    let mut attach = Reply::Json(VectorFile("uploaded", "in_progress"));
    attach.delay = Duration::from_millis(100);
    let fixture = Sequence::New(
        vec![
            upload,
            attach,
            Reply::Json(VectorFile("uploaded", "completed")),
        ],
        0,
    )?;
    let client = fixture.Client()?;
    let request = VectorUploadAndPollRequest {
        file: UploadBytes("a.bin"),
        attributes: Optional::Missing,
        chunkingStrategy: None,
    };
    assert_eq!(
        client
            .VectorStores()
            .Files()
            .UploadAndPoll("store", request, deadline)
            .await?
            .id,
        "uploaded"
    );
    assert_eq!(fixture.Finish()?.len(), 3);
    let fixture = Sequence::New(
        vec![Reply::Json(VectorFile("file", "in_progress")).Hint(5000)],
        0,
    )?;
    let client = fixture.Client()?;
    let opts = PollOptions {
        interval: None,
        ..deadline
    };
    assert!(matches!(
        client
            .VectorStores()
            .Files()
            .Poll("store", "file", opts)
            .await,
        Err(Error::Transport(TransportKind::Timeout))
    ));
    assert_eq!(fixture.Finish()?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn VideoTerminalStatusPreservesTypedFailureAndDoesNotPollAgain() -> TestResult {
    for status in ["completed", "failed"] {
        let mut value = Video("video_synthetic", status);
        if status == "failed" {
            value["error"] = json!({"code":"synthetic_failure","message":"fixture"});
        }
        let fixture = Sequence::New(vec![Reply::Json(value)], 0)?;
        let client = fixture.Client()?;
        let result = client
            .Videos()
            .Poll(
                "video_synthetic",
                PollOptions {
                    interval: None,
                    ..Poll()
                },
            )
            .await?;
        assert_eq!(result.id, "video_synthetic");
        assert_eq!(serde_json::to_value(result.status.clone())?, json!(status));
        if status == "failed" {
            assert!(
                matches!(result.error,Optional::Value(error) if error.code=="synthetic_failure")
            );
        }
        let records = fixture.Finish()?;
        assert_eq!(records.len(), 1);
        CheckPoll(&records[0], "/v1/videos/video_synthetic", None);
    }
    Ok(())
}

fn AssistantRun(thread: &str, id: &str, status: &str) -> Value {
    let mut sample:Value=serde_json::from_str(r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#).expect("Pinned synthetic model sample");
    sample["thread_id"] = json!(thread);
    sample["id"] = json!(id);
    sample["status"] = json!(status);
    sample
}

#[tokio::test]
async fn AssistantsCreatePollAndSubmitStopsAtRequiresAction() -> TestResult {
    use openai::ExtraResources::{
        GenBetaThreadsRunStatusLiteral, GenBetaThreadsRunsCreateRequest,
        GenBetaThreadsRunsSubmitToolOutputsRequest,
    };
    let seq = Sequence::New(
        vec![
            Reply::Json(AssistantRun("thread_fixture", "run_fixture", "queued")),
            Reply::Json(AssistantRun("thread_fixture", "run_fixture", "in_progress")).Hint(1),
            Reply::Json(AssistantRun(
                "thread_fixture",
                "run_fixture",
                "requires_action",
            )),
        ],
        0,
    )?;
    let client = seq.Client()?;
    let req: GenBetaThreadsRunsCreateRequest =
        serde_json::from_value(json!({"assistant_id":"asst_fixture","stream":true}))?;
    let options = RequestOptions::New().WithHeader("X-Fixture", "same")?;
    let result = client
        .Beta()
        .Threads()
        .Runs()
        .CreateAndPoll(
            "thread_fixture",
            &req,
            PollOptions {
                interval: None,
                ..Poll()
            },
            options,
        )
        .await?;
    assert_eq!(
        result.status,
        GenBetaThreadsRunStatusLiteral::RequiresAction
    );
    let records = seq.Finish()?;
    assert_eq!(records.len(), 3);
    assert_eq!(records[0].target, "/v1/threads/thread_fixture/runs");
    assert_eq!(
        serde_json::from_slice::<Value>(&records[0].body)?["stream"],
        false
    );
    for record in &records {
        assert_eq!(
            record.headers.get("openai-beta").map(String::as_str),
            Some("assistants=v2")
        );
        assert_eq!(
            record.headers.get("x-fixture").map(String::as_str),
            Some("same")
        );
    }
    assert!(!records[0].headers.contains_key("x-stainless-poll-helper"));
    for record in &records[1..] {
        CheckPoll(record, "/v1/threads/thread_fixture/runs/run_fixture", None);
    }
    let seq = Sequence::New(
        vec![
            Reply::Json(AssistantRun("thread_fixture", "run_fixture", "queued")),
            Reply::Json(AssistantRun("thread_fixture", "run_fixture", "completed")),
        ],
        0,
    )?;
    let client = seq.Client()?;
    let req: GenBetaThreadsRunsSubmitToolOutputsRequest = serde_json::from_value(
        json!({"tool_outputs":[{"tool_call_id":"tool_fixture","output":"answer"}]}),
    )?;
    let result = client
        .Beta()
        .Threads()
        .Runs()
        .SubmitToolOutputsAndPoll(
            "thread_fixture",
            "run_fixture",
            &req,
            Poll(),
            RequestOptions::New(),
        )
        .await?;
    assert_eq!(result.status, GenBetaThreadsRunStatusLiteral::Completed);
    let records = seq.Finish()?;
    assert_eq!(
        records[0].target,
        "/v1/threads/thread_fixture/runs/run_fixture/submit_tool_outputs"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&records[0].body)?,
        json!({"stream":false,"tool_outputs":[{"tool_call_id":"tool_fixture","output":"answer"}]})
    );
    CheckPoll(
        &records[1],
        "/v1/threads/thread_fixture/runs/run_fixture",
        Some("0"),
    );
    Ok(())
}
#[tokio::test]
async fn AssistantsThreadCreateRunAndPollUsesReturnedThreadAndTerminalStates() -> TestResult {
    use openai::ExtraResources::{
        GenBetaThreadsCreateAndRunRequest, GenBetaThreadsRunStatusLiteral,
    };
    let seq = Sequence::New(
        vec![
            Reply::Json(AssistantRun("returned_thread", "returned_run", "queued")),
            Reply::Json(AssistantRun("returned_thread", "returned_run", "completed")),
        ],
        0,
    )?;
    let client = seq.Client()?;
    let req: GenBetaThreadsCreateAndRunRequest =
        serde_json::from_value(json!({"assistant_id":"asst_fixture"}))?;
    let result = client
        .Beta()
        .Threads()
        .CreateAndRunPoll(&req, Poll(), RequestOptions::New())
        .await?;
    assert_eq!(result.status, GenBetaThreadsRunStatusLiteral::Completed);
    let records = seq.Finish()?;
    assert_eq!(records[0].target, "/v1/threads/runs");
    assert_eq!(
        serde_json::from_slice::<Value>(&records[0].body)?["stream"],
        false
    );
    CheckPoll(
        &records[1],
        "/v1/threads/returned_thread/runs/returned_run",
        Some("0"),
    );
    for state in [
        "requires_action",
        "cancelled",
        "completed",
        "failed",
        "expired",
        "incomplete",
    ] {
        let mock = Mock::New(&AssistantRun("thread_fixture", "run_fixture", state).to_string())?;
        let client = mock.Client()?;
        let actual = client
            .Beta()
            .Threads()
            .Runs()
            .Poll(
                "thread_fixture",
                "run_fixture",
                Poll(),
                RequestOptions::New(),
            )
            .await?;
        assert_eq!(serde_json::to_value(actual)?["status"], state);
        CheckPoll(
            &mock.Finish()?,
            "/v1/threads/thread_fixture/runs/run_fixture",
            Some("0"),
        );
    }
    let mock = Mock::New(&AssistantRun("other", "wrong", "queued").to_string())?;
    let client = mock.Client()?;
    assert!(matches!(
        client
            .Beta()
            .Threads()
            .Runs()
            .Poll(
                "thread_fixture",
                "run_fixture",
                Poll(),
                RequestOptions::New()
            )
            .await,
        Err(Error::InvalidResponse("Assistant run identity mismatch"))
    ));
    mock.Finish()?;
    Ok(())
}
fn AssistantSse() -> String {
    format!(
        "event: thread.run.created\r\ndata: {}\r\n\r\nevent: thread.message.delta\r\ndata: {{\"id\":\"msg_fixture\",\"delta\":{{}}}}\r\n\r\nevent: thread.run.completed\r\ndata: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        AssistantRun("thread_fixture", "run_fixture", "queued"),
        AssistantRun("thread_fixture", "run_fixture", "completed")
    )
}
#[tokio::test]
async fn AssistantsFourManagedStreamHelpersOwnRunAndClose() -> TestResult {
    use openai::AssistantWorkflows::AssistantManagedEvent;
    use openai::ExtraResources::{
        GenBetaThreadsCreateAndRunRequest, GenBetaThreadsRunStatusLiteral,
        GenBetaThreadsRunsCreateRequest, GenBetaThreadsRunsSubmitToolOutputsRequest,
    };
    let create: GenBetaThreadsRunsCreateRequest =
        serde_json::from_value(json!({"assistant_id":"asst_fixture"}))?;
    let thread: GenBetaThreadsCreateAndRunRequest =
        serde_json::from_value(json!({"assistant_id":"asst_fixture"}))?;
    let submit: GenBetaThreadsRunsSubmitToolOutputsRequest = serde_json::from_value(
        json!({"tool_outputs":[{"tool_call_id":"tool_fixture","output":"answer"}]}),
    )?;
    for mode in 0..4 {
        let mock = Mock::Sse(&AssistantSse())?;
        let client = mock.Client()?;
        let mut stream = match mode {
            0 => {
                client
                    .Beta()
                    .Threads()
                    .ManagedCreateAndRunStream(&thread)
                    .await?
            }
            1 => {
                client
                    .Beta()
                    .Threads()
                    .Runs()
                    .CreateAndStream("thread_fixture", &create)
                    .await?
            }
            2 => {
                client
                    .Beta()
                    .Threads()
                    .Runs()
                    .Stream("thread_fixture", &create)
                    .await?
            }
            _ => {
                client
                    .Beta()
                    .Threads()
                    .Runs()
                    .SubmitToolOutputsManagedStream("thread_fixture", "run_fixture", &submit)
                    .await?
            }
        };
        assert!(!stream.IsClosed());
        assert!(matches!(
            stream.Next().await?,
            Some(AssistantManagedEvent::Run { .. })
        ));
        assert!(matches!(
            stream.Next().await?,
            Some(AssistantManagedEvent::Other { .. })
        ));
        let result = stream.Collect().await?;
        assert_eq!(result.status, GenBetaThreadsRunStatusLiteral::Completed);
        let record = mock.Finish()?;
        assert_eq!(
            record.headers.get("accept").map(String::as_str),
            Some("text/event-stream")
        );
        assert_eq!(
            record.headers.get("openai-beta").map(String::as_str),
            Some("assistants=v2")
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&record.body)?["stream"],
            true
        );
        assert_eq!(
            record.target,
            match mode {
                0 => "/v1/threads/runs",
                1 | 2 => "/v1/threads/thread_fixture/runs",
                _ => "/v1/threads/thread_fixture/runs/run_fixture/submit_tool_outputs",
            }
        );
    }
    Ok(())
}

fn AgentSelection(path: &str, name: &str, bytes: &[u8]) -> openai::AgentFiles::AgentFileSelection {
    openai::AgentFiles::AgentFileSelection {
        destination: path.into(),
        file: FileData::New(name, bytes.to_vec()),
    }
}
fn AgentEnvironmentFile(path: &str) -> Value {
    json!({"environment_id":"env_fixture","object":"agent.environment.file","path":path,"size_bytes":3})
}
#[tokio::test]
async fn AgentFilesPrepareAndStageThroughRealLoopbackAndFailureProgress() -> TestResult {
    use openai::AgentFiles::AgentFileStage;
    let seq = Sequence::New(
        vec![
            Reply::Json(File("uploaded_one")),
            Reply::Json(File("uploaded_two")),
        ],
        0,
    )?;
    let client = seq.Client()?;
    let result = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Prepare(
            vec![
                AgentSelection("/workspace/one.bin", "one.bin", b"abc"),
                AgentSelection("/workspace/nested/two.bin", "two.bin", b"def"),
            ],
            RequestOptions::New(),
        )
        .await?;
    assert_eq!(result.uploadedFileIds, vec!["uploaded_one", "uploaded_two"]);
    assert_eq!(result.files[1].path, "/workspace/nested/two.bin");
    let records = seq.Finish()?;
    for (record, bytes) in records.iter().zip(["abc", "def"]) {
        assert_eq!(record.target, "/v1/files");
        let body = String::from_utf8(record.body.clone())?;
        assert!(
            body.contains("name=\"purpose\"") && body.contains("user_data") && body.contains(bytes)
        );
    }
    let seq = Sequence::New(
        vec![
            Reply::Json(File("uploaded")),
            Reply::Json(AgentEnvironmentFile("/workspace/result.bin")),
        ],
        0,
    )?;
    let client = seq.Client()?;
    let staged = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Upload(
            "env_fixture",
            AgentSelection("/workspace/result.bin", "result.bin", b"abc"),
            RequestOptions::New(),
        )
        .await?;
    assert_eq!(staged.uploadedFileId, "uploaded");
    assert_eq!(staged.file.environmentId, "env_fixture");
    let records = seq.Finish()?;
    assert_eq!(records[0].target, "/v1/files");
    assert_eq!(
        records[1].target,
        "/v1/agents/environments/env_fixture/files"
    );
    assert_eq!(
        records[1].headers.get("openai-beta").map(String::as_str),
        Some("agents=v1")
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&records[1].body)?,
        json!({"type":"file_id","file_id":"uploaded","path":"/workspace/result.bin"})
    );
    let mut forbidden = Reply::Json(json!({"error":{"message":"fixture"}}));
    forbidden.status = "400 Bad Request";
    let seq = Sequence::New(vec![Reply::Json(File("file_1")), forbidden], 0)?;
    let client = seq.Client()?;
    let failure = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Prepare(
            vec![
                AgentSelection("/workspace/a", "source.txt", b"abc"),
                AgentSelection("/workspace/b", "source.txt", b"abc"),
            ],
            RequestOptions::New(),
        )
        .await
        .unwrap_err();
    assert_eq!(failure.stage, AgentFileStage::Upload);
    assert_eq!(failure.prepared.uploadedFileIds, vec!["file_1"]);
    assert_eq!(failure.prepared.files[0].path, "/workspace/a");
    let records = seq.Finish()?;
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|r| r.method == "POST"));
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithMaxRetries(0)?,
    )?;
    for selection in [
        vec![AgentSelection("/workspace/../outside", "x", b"1")],
        vec![AgentSelection("/workspace/.codex/private", "x", b"1")],
        vec![
            AgentSelection("/workspace/a", "x", b"1"),
            AgentSelection("/workspace/a/child", "y", b"2"),
        ],
    ] {
        let failure = client
            .Beta()
            .Agents()
            .Environments()
            .Files()
            .Prepare(selection, RequestOptions::New())
            .await
            .unwrap_err();
        assert_eq!(failure.stage, AgentFileStage::Validate);
    }
    let failure = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Prepare(
            vec![
                AgentSelection("/workspace/a", "a", b"1"),
                AgentSelection("/workspace/b", "b", b"2"),
            ],
            RequestOptions::New().WithIdempotencyKey("fixture-key")?,
        )
        .await
        .unwrap_err();
    assert_eq!(failure.stage, AgentFileStage::Validate);
    Ok(())
}
#[tokio::test]
async fn AgentDirectoryExplicitPatternsTrustedSnapshotAndPreparedUpload() -> TestResult {
    use openai::AgentFiles::SelectAgentDirectory;
    // Fixture owns only these exact newly created synthetic files; no recursive
    // cleanup and no ambient user's directory traversal.
    let base = std::env::current_dir()?.join("target").join(format!(
        "agent-helper-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    std::fs::create_dir(&base)?;
    let nested = base.join("nested");
    std::fs::create_dir(&nested)?;
    std::fs::write(base.join("one.txt"), b"abc")?;
    std::fs::write(nested.join("two.txt"), b"def")?;
    std::fs::write(base.join(".env.fixture"), b"synthetic")?;
    let patterns = vec!["**/*.txt".into(), "one.txt".into()];
    let selected = SelectAgentDirectory(&base, "/workspace/input", &patterns)?;
    assert_eq!(selected.len(), 2);
    assert_eq!(selected[0].destination, "/workspace/input/nested/two.txt");
    assert_eq!(selected[0].file.bytes, b"def");
    assert!(SelectAgentDirectory(&base, "/workspace/input", &["../*".into()]).is_err());
    assert!(SelectAgentDirectory(&base, "/workspace/input", &[".env.fixture".into()]).is_err());
    let seq = Sequence::New(
        vec![Reply::Json(File("file_two")), Reply::Json(File("file_one"))],
        0,
    )?;
    let client = seq.Client()?;
    let prepared = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .PrepareDirectory(&base, "/workspace/input", &patterns, RequestOptions::New())
        .await?;
    assert_eq!(prepared.uploadedFileIds, vec!["file_two", "file_one"]);
    assert_eq!(seq.Finish()?.len(), 2);
    std::fs::remove_file(base.join("one.txt"))?;
    std::fs::remove_file(nested.join("two.txt"))?;
    std::fs::remove_file(base.join(".env.fixture"))?;
    std::fs::remove_dir(nested)?;
    std::fs::remove_dir(base)?;
    Ok(())
}
fn AgentSession(status: &str) -> Value {
    let mut sample:Value=serde_json::from_str(r#"{"agent":{"compaction":{"async":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}]},"created_at":1,"environment":{"fixture":true},"error":"fixture","expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"required_actions":[{"fixture":true}],"review":"none","spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"]}"#).expect("Pinned synthetic fixture");
    sample["id"] = json!("session_fixture");
    sample["status"] = json!(status);
    sample
}
fn AgentArtifact(id: &str, turn: &str, path: &str) -> Value {
    json!({"created_at":1,"environment_id":"env_fixture","id":id,"object":"agent.session.artifact","path":path,"session_id":"session_fixture","size_bytes":3,"turn_id":turn})
}
#[tokio::test]
async fn AgentArtifactsScopedTurnPathAcrossPagesAndBinaryOwnership() -> TestResult {
    use openai::AgentTurns::AgentTurnResult;
    let result = AgentTurnResult {
        sessionId: "session_fixture".into(),
        turnId: "turn_fixture".into(),
        events: vec![],
    };
    let first = json!({"data":[AgentArtifact("wrong","other_turn","/workspace/outputs/result")],"has_more":true,"object":"list"});
    let second = json!({"data":[AgentArtifact("right","turn_fixture","/workspace/outputs/result")],"has_more":false,"object":"list"});
    let seq = Sequence::New(
        vec![Reply::Json(first.clone()), Reply::Json(second.clone())],
        0,
    )?;
    let client = seq.Client()?;
    let artifacts = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .ForResult(&result, 4)?;
    let found = artifacts
        .Find("/workspace/outputs/result", RequestOptions::New())
        .await?;
    assert_eq!(found.id, "right");
    let records = seq.Finish()?;
    assert_eq!(
        records[0].target,
        "/v1/agents/sessions/session_fixture/artifacts"
    );
    assert!(records[1].target.contains("after=wrong"));
    let duplicates = json!({"data":[AgentArtifact("right","turn_fixture","/workspace/outputs/result"),AgentArtifact("second","turn_fixture","/workspace/outputs/result")],"has_more":false,"object":"list"});
    let mock = Mock::New(&duplicates.to_string())?;
    let client = mock.Client()?;
    let artifacts = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .ForResult(&result, 4)?;
    assert!(
        artifacts
            .Find("/workspace/outputs/result", RequestOptions::New())
            .await
            .is_err()
    );
    mock.Finish()?;
    let seq = Sequence::New(
        vec![
            Reply::Json(first),
            Reply::Json(second),
            Reply {
                status: "200 OK",
                mime: "application/octet-stream",
                body: "a\0b".into(),
                hint: None,
                delay: Duration::ZERO,
            },
        ],
        0,
    )?;
    let client = seq.Client()?;
    let artifacts = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .ForResult(&result, 4)?;
    let mut bytes = Vec::new();
    let downloaded = artifacts
        .DownloadTo(
            "/workspace/outputs/result",
            &mut bytes,
            RequestOptions::New(),
        )
        .await?;
    assert_eq!(downloaded.id, "right");
    assert_eq!(bytes, b"a\0b");
    let records = seq.Finish()?;
    assert_eq!(
        records[2].target,
        "/v1/agents/sessions/session_fixture/artifacts/right/content"
    );
    assert_eq!(
        records[2].headers.get("accept").map(String::as_str),
        Some("application/octet-stream")
    );
    Ok(())
}
#[tokio::test]
async fn AgentTurnSubscribesBeforeSubmitDeduplicatesAndObservesOwnCompletedTurn() -> TestResult {
    use openai::AgentTurns::{AgentTurnInput, AgentTurnLimits, AgentTurnStop};
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let address = listener.local_addr()?;
    listener.set_nonblocking(true)?;
    let events = [
        json!({"type":"agent.session.idle","event_id":"old_idle","session":{"id":"session_fixture"}}),
        json!({"type":"agent.session.turn.created","event_id":"turn_created","turn_id":"turn_fixture","turn":{"subagent_id":null}}),
        json!({"type":"agent.session.turn.created","event_id":"other","turn_id":"sub_turn","turn":{"subagent_id":"sub"}}),
        json!({"type":"agent.session.turn.completed","event_id":"sub_end","turn_id":"sub_turn"}),
        json!({"type":"agent.session.turn.completed","event_id":"turn_end","turn_id":"turn_fixture"}),
        json!({"type":"agent.session.turn.completed","event_id":"turn_end","turn_id":"turn_fixture"}),
        json!({"type":"agent.session.idle","event_id":"new_idle","session":{"id":"session_fixture"}}),
    ];
    let sse = events
        .iter()
        .map(|e| format!("data: {}\r\n\r\n", e))
        .collect::<String>();
    let worker = thread::spawn(move || -> Result<Records, String> {
        let mut one = Accept(&listener)?;
        let first = ReadRequest(&mut one)?;
        Respond(&mut one, &Reply::Json(AgentSession("idle")))?;
        drop(one);
        let mut stream = Accept(&listener)?;
        let second = ReadRequest(&mut stream)?;
        write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",sse.len()).map_err(|e|e.to_string())?;
        stream.flush().map_err(|e| e.to_string())?;
        let mut post = Accept(&listener)?;
        let third = ReadRequest(&mut post)?;
        write!(
            post,
            "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )
        .map_err(|e| e.to_string())?;
        post.flush().map_err(|e| e.to_string())?;
        drop(post);
        stream
            .write_all(sse.as_bytes())
            .map_err(|e| e.to_string())?;
        stream.flush().map_err(|e| e.to_string())?;
        Ok(vec![first, second, third])
    });
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl(&format!("http://{address}/v1"))?
            .WithMaxRetries(0)?,
    )?;
    let stream = client
        .Beta()
        .Agents()
        .Sessions()
        .Stream(
            "session_fixture",
            AgentTurnInput::Text("hello".into()),
            "fixture-idempotency",
            AgentTurnLimits::default(),
            RequestOptions::New(),
        )
        .await?;
    assert!(!stream.IsClosed());
    let observation = stream.Collect().await?;
    assert_eq!(observation.stop, AgentTurnStop::Completed);
    let result = observation.Completed()?;
    assert_eq!(result.turnId, "turn_fixture");
    assert_eq!(result.events.len(), 6);
    let records = worker.join().map_err(|_| "Agent fixture panic")??;
    assert_eq!(
        records
            .iter()
            .map(|r| r.method.as_str())
            .collect::<Vec<_>>(),
        vec!["GET", "GET", "POST"]
    );
    for r in &records {
        assert_eq!(
            r.headers.get("openai-beta").map(String::as_str),
            Some("agents=v1")
        );
    }
    assert_eq!(
        records[1].target,
        "/v1/agents/sessions/session_fixture/events"
    );
    assert_eq!(
        records[1].headers.get("accept").map(String::as_str),
        Some("text/event-stream")
    );
    assert_eq!(
        records[2]
            .headers
            .get("idempotency-key")
            .map(String::as_str),
        Some("fixture-idempotency")
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&records[2].body)?,
        json!({"events":[{"type":"agent.session.input.message","input":[{"role":"user","content":[{"type":"input_text","text":"hello"}]}]}]})
    );
    let mock = Mock::New(&AgentSession("in_progress").to_string())?;
    let client = mock.Client()?;
    assert!(
        client
            .Beta()
            .Agents()
            .Sessions()
            .Stream(
                "session_fixture",
                AgentTurnInput::Text("hello".into()),
                "fixture",
                AgentTurnLimits::default(),
                RequestOptions::New()
            )
            .await
            .is_err()
    );
    assert_eq!(mock.Finish()?.method, "GET");
    Ok(())
}

#[tokio::test]
async fn PinnedAgentInvalidDestinationsAndEmptyEnvironmentNoDispatch() -> TestResult {
    use openai::AgentFiles::AgentFileStage;
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithMaxRetries(0)?,
    )?;
    for destination in [
        "/tmp/source",
        "/workspace/../source",
        "/workspace//source",
        "/workspace/./source",
        "/workspace/source/",
        "/workspace/a\\b",
        "/workspace/\0",
        "/workspace/.codex/source",
        "/workspace/.managed-agents/source",
        "/workspace/.managed-agents-internal/source",
        "/workspace/outputs",
    ] {
        let error = client
            .Beta()
            .Agents()
            .Environments()
            .Files()
            .Prepare(
                vec![AgentSelection(destination, "source.txt", b"abc")],
                RequestOptions::New(),
            )
            .await
            .unwrap_err();
        assert_eq!(error.stage, AgentFileStage::Validate);
        assert!(matches!(error.error, Error::InvalidRequest(_)));
        assert!(error.prepared.uploadedFileIds.is_empty());
    }
    let error = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Upload(
            "",
            AgentSelection("/workspace/source.txt", "source.txt", b"abc"),
            RequestOptions::New(),
        )
        .await
        .unwrap_err();
    assert_eq!(error.stage, AgentFileStage::Validate);
    assert!(
        matches!(error.error,Error::InvalidRequest(ref message) if message.contains("environment_id"))
    );
    assert!(error.prepared.uploadedFileIds.is_empty());
    Ok(())
}
#[tokio::test]
async fn AgentStageFailureRetainsUploadIdAndDoesNotCancel() -> TestResult {
    let mut bad = Reply::Json(json!({"error":{"message":"fixture"}}));
    bad.status = "400 Bad Request";
    let seq = Sequence::New(vec![Reply::Json(File("confirmed_stage")), bad], 0)?;
    let client = seq.Client()?;
    let error = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Upload(
            "env_fixture",
            AgentSelection("/workspace/source.txt", "source.txt", b"abc"),
            RequestOptions::New(),
        )
        .await
        .unwrap_err();
    assert_eq!(error.stage, openai::AgentFiles::AgentFileStage::Attach);
    assert_eq!(error.prepared.uploadedFileIds, vec!["confirmed_stage"]);
    assert_eq!(error.prepared.files[0].path, "/workspace/source.txt");
    let records = seq.Finish()?;
    assert_eq!(records.len(), 2);
    assert!(records.iter().all(|r| r.method == "POST"));
    Ok(())
}
#[tokio::test]
async fn PinnedAgentRequiresIdleSessionBeforeSubscription() -> TestResult {
    use openai::AgentTurns::{AgentTurnInput, AgentTurnLimits};
    let mut session = AgentSession("in_progress");
    session["id"] = json!("session_test");
    let mock = Mock::New(&session.to_string())?;
    let client = mock.Client()?;
    let result = client
        .Beta()
        .Agents()
        .Sessions()
        .Stream(
            "session_test",
            AgentTurnInput::Text("Hello".into()),
            "input-key",
            AgentTurnLimits::default(),
            RequestOptions::New(),
        )
        .await;
    assert!(matches!(result,Err(Error::InvalidRequest(ref detail)) if detail.contains("idle")));
    let record = mock.Finish()?;
    assert_eq!(record.method, "GET");
    assert_eq!(record.target, "/v1/agents/sessions/session_test");
    Ok(())
}

#[tokio::test]
async fn LegacyRunsPollRequiresActionReturnsPayloadAndExactlyOneObservedSleep() -> TestResult {
    use openai::ExtraResources::GenBetaThreadsRunStatusLiteral;
    let mut terminal = AssistantRun("thread_fixture", "run_fixture", "requires_action");
    let action = json!({"type":"submit_tool_outputs","submit_tool_outputs":{"tool_calls":[{"id":"call_fixture","type":"function","function":{"name":"lookup","arguments":"{}"}}]}});
    terminal["required_action"] = action.clone();
    let seq = Sequence::New(
        vec![
            Reply::Json(AssistantRun("thread_fixture", "run_fixture", "in_progress")).Hint(25),
            Reply::Json(terminal.clone()).Hint(5000),
        ],
        0,
    )?;
    let client = seq.Client()?;
    let mut durations = vec![];
    let result = client
        .Beta()
        .Threads()
        .Runs()
        .PollObserved(
            "thread_fixture",
            "run_fixture",
            PollOptions {
                interval: None,
                maxWait: Some(Duration::from_secs(3)),
                maxAttempts: 3,
            },
            RequestOptions::New(),
            |delay| durations.push(delay),
        )
        .await?;
    assert_eq!(
        result.status,
        GenBetaThreadsRunStatusLiteral::RequiresAction
    );
    assert_eq!(serde_json::to_value(result)?["required_action"], action);
    assert_eq!(durations, [Duration::from_millis(25)]);
    let records = seq.Finish()?;
    assert_eq!(records.len(), 2);
    for record in records {
        CheckPoll(&record, "/v1/threads/thread_fixture/runs/run_fixture", None);
        assert_eq!(
            record.headers.get("openai-beta").map(String::as_str),
            Some("assistants=v2")
        );
    }
    Ok(())
}

#[tokio::test]
async fn LegacyRunsPollLatchesFirstHintFallbackAndExplicitInterval() -> TestResult {
    for (first, second, interval, expected) in [
        (Some(5), Some(5000), None, 5),
        (None, Some(5), None, 1000),
        (
            Some(86_400_001),
            Some(5000),
            Some(Duration::from_millis(7)),
            7,
        ),
    ] {
        let pending = |hint: Option<u64>| {
            let mut reply =
                Reply::Json(AssistantRun("thread_fixture", "run_fixture", "in_progress"));
            reply.hint = hint;
            reply
        };
        let seq = Sequence::New(
            vec![
                pending(first),
                pending(second),
                Reply::Json(AssistantRun("thread_fixture", "run_fixture", "completed")),
            ],
            0,
        )?;
        let client = seq.Client()?;
        let mut durations = vec![];
        let result = client
            .Beta()
            .Threads()
            .Runs()
            .PollObserved(
                "thread_fixture",
                "run_fixture",
                PollOptions {
                    interval,
                    maxWait: Some(Duration::from_secs(4)),
                    maxAttempts: 4,
                },
                RequestOptions::New(),
                |delay| durations.push(delay),
            )
            .await?;
        assert_eq!(serde_json::to_value(result)?["status"], "completed");
        assert_eq!(durations, [Duration::from_millis(expected); 2]);
        let records = seq.Finish()?;
        assert_eq!(records.len(), 3);
        for record in records {
            CheckPoll(
                &record,
                "/v1/threads/thread_fixture/runs/run_fixture",
                interval.map(|_| "7"),
            );
        }
    }
    Ok(())
}

#[tokio::test]
async fn PinnedLegacyRunPollAllTerminalAndIntervalCasesPreserveCallerWire() -> TestResult {
    for terminal in [
        "requires_action",
        "cancelled",
        "completed",
        "failed",
        "expired",
        "incomplete",
    ] {
        for (hint, interval, expected) in [
            (None, None, 1000),
            (Some(125), None, 125),
            (Some(125), Some(Duration::from_millis(275)), 275),
        ] {
            let mut first = Reply::Json(AssistantRun(
                "thread-synthetic",
                "run-synthetic",
                "in_progress",
            ));
            first.hint = hint;
            let mut last = Reply::Json(AssistantRun("thread-synthetic", "run-synthetic", terminal));
            last.hint = hint;
            let fixture = Sequence::New(vec![first, last], 0)?;
            let client = fixture.Client()?;
            let options = RequestOptions::New()
                .WithHeader("OpenAI-Beta", "caller-beta")?
                .WithHeader("X-Stainless-Poll-Helper", "caller")?
                .WithTimeout(Duration::from_millis(4500))?;
            let mut durations = vec![];
            let result = client
                .Beta()
                .Threads()
                .Runs()
                .PollObservedWithQuery(
                    "thread-synthetic",
                    "run-synthetic",
                    &[("probe", "yes")],
                    PollOptions {
                        interval,
                        maxWait: Some(Duration::from_secs(5)),
                        maxAttempts: 3,
                    },
                    options,
                    |delay| durations.push(delay),
                )
                .await?;
            assert_eq!(serde_json::to_value(result)?["status"], terminal);
            assert_eq!(durations, [Duration::from_millis(expected)]);
            let records = fixture.Finish()?;
            assert_eq!(records.len(), 2);
            for record in records {
                assert_eq!(record.method, "GET");
                assert_eq!(
                    record.target,
                    "/v1/threads/thread-synthetic/runs/run-synthetic?probe=yes"
                );
                assert!(record.body.is_empty());
                assert_eq!(
                    record.headers.get("openai-beta").map(String::as_str),
                    Some("caller-beta")
                );
                assert_eq!(
                    record
                        .headers
                        .get("x-stainless-poll-helper")
                        .map(String::as_str),
                    Some("caller")
                );
                assert_eq!(
                    record
                        .headers
                        .get("x-stainless-custom-poll-interval")
                        .map(String::as_str),
                    interval.map(|_| "275")
                );
            }
        }
    }
    Ok(())
}
