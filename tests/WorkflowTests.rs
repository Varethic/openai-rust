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
    body: String,
    hint: Option<u64>,
    delay: Duration,
}
impl Reply {
    fn Json(body: Value) -> Self {
        Self {
            status: "200 OK",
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
    write!(socket,"HTTP/1.1 {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{}Connection: close\r\n\r\n{}",reply.status,reply.body.len(),hint,reply.body).map_err(|e|e.to_string())?;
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
