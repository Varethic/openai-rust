use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use openai::Batches::{BatchCreateRequest, BatchEndpoint, BatchListQuery};
use openai::Embeddings::{
    EmbeddingCreateRequest, EmbeddingEncoding, EmbeddingInput, EmbeddingVector,
};
use openai::Files::{
    ExpiresAfter, FileCreateRequest, FileData, FileListQuery, FilePurpose, FileWaitOptions,
};
use openai::Models::{CursorQuery, Optional, PageOrder};
use openai::Moderations::{
    ModerationCreateRequest, ModerationImageUrl, ModerationInput, ModerationPart,
};
use openai::Uploads::{
    ChunkUploadOptions, UploadCompleteRequest, UploadCreateRequest, UploadStage,
};
use openai::{Client, Config, Error, TransportKind};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

type TestResult = Result<(), Box<dyn StdError>>;

struct Reply {
    status: &'static str,
    contentType: &'static str,
    body: Vec<u8>,
}

impl Reply {
    fn Json(value: Value) -> Self {
        Self {
            status: "200 OK",
            contentType: "application/json",
            body: value.to_string().into_bytes(),
        }
    }

    fn Binary(bytes: Vec<u8>) -> Self {
        Self {
            status: "200 OK",
            contentType: "application/octet-stream",
            body: bytes,
        }
    }

    fn Failure() -> Self {
        Self {
            status: "500 Internal Server Error",
            contentType: "application/json",
            body: b"{\"error\":{\"message\":\"fixture failure\"}}".to_vec(),
        }
    }
}

struct Part {
    headers: String,
    bytes: Vec<u8>,
}

struct Captured {
    method: String,
    target: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

fn Find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

impl Captured {
    fn Route(&self, method: &str, path: &str) -> TestResult {
        assert_eq!(self.method, method);
        let url = reqwest::Url::parse(&format!("http://fixture{}", self.target))?;
        assert_eq!(url.path(), path);
        assert_eq!(
            self.headers.get("authorization").map(String::as_str),
            Some("Bearer fixture")
        );
        assert_eq!(
            self.headers.get("x-stainless-lang").map(String::as_str),
            Some("rust")
        );
        Ok(())
    }

    fn Query(&self) -> Result<Vec<(String, String)>, Box<dyn StdError>> {
        let url = reqwest::Url::parse(&format!("http://fixture{}", self.target))?;
        Ok(url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect())
    }

    fn Json(&self) -> Result<Value, serde_json::Error> {
        serde_json::from_slice(&self.body)
    }

    fn BinaryAccept(&self) {
        assert_eq!(
            self.headers.get("accept").map(String::as_str),
            Some("application/binary")
        );
    }

    fn Multipart(&self) -> Result<Vec<Part>, Box<dyn StdError>> {
        let contentType = self
            .headers
            .get("content-type")
            .ok_or("Missing multipart header")?;
        let boundary = contentType
            .strip_prefix("multipart/form-data; boundary=")
            .ok_or("Invalid multipart header")?;
        let delimiter = format!("--{boundary}").into_bytes();
        let nextDelimiter = format!("\r\n--{boundary}").into_bytes();
        let mut bytes = self.body.as_slice();
        let mut parts = Vec::new();
        loop {
            bytes = bytes
                .strip_prefix(delimiter.as_slice())
                .ok_or("Invalid multipart boundary")?;
            if bytes == b"--\r\n" || bytes == b"--" {
                return Ok(parts);
            }
            bytes = bytes
                .strip_prefix(b"\r\n")
                .ok_or("Missing multipart separator")?;
            let headerEnd = Find(bytes, b"\r\n\r\n").ok_or("Missing part headers")?;
            let headers = std::str::from_utf8(&bytes[..headerEnd])?.to_owned();
            let content = &bytes[headerEnd + 4..];
            let end = Find(content, &nextDelimiter).ok_or("Missing next part delimiter")?;
            parts.push(Part {
                headers,
                bytes: content[..end].to_vec(),
            });
            bytes = &content[end + 2..];
        }
    }
}

fn Read(stream: &mut TcpStream) -> Result<Captured, String> {
    stream
        .set_nonblocking(false)
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|error| error.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader
        .read_line(&mut first)
        .map_err(|error| error.to_string())?;
    let mut words = first.split_whitespace();
    let method = words.next().ok_or("Missing method")?.to_owned();
    let target = words.next().ok_or("Missing target")?.to_owned();
    let mut headers = BTreeMap::new();
    for _ in 0..128 {
        let mut line = String::new();
        if reader
            .read_line(&mut line)
            .map_err(|error| error.to_string())?
            == 0
        {
            return Err("Unexpected header EOF".into());
        }
        if line == "\r\n" {
            let length = headers
                .get("content-length")
                .map(|value: &String| value.parse::<usize>())
                .transpose()
                .map_err(|error| error.to_string())?
                .unwrap_or(0);
            if length > 1_048_576 {
                return Err("Fixture body limit".into());
            }
            let mut body = vec![0; length];
            reader
                .read_exact(&mut body)
                .map_err(|error| error.to_string())?;
            return Ok(Captured {
                method,
                target,
                headers,
                body,
            });
        }
        let (name, value) = line.split_once(':').ok_or("Malformed header")?;
        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
    }
    Err("Fixture header limit".into())
}

struct Scripted {
    baseUrl: String,
    worker: JoinHandle<Result<Vec<Captured>, String>>,
}

impl Scripted {
    fn New(replies: Vec<Reply>) -> Result<Self, Box<dyn StdError>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let worker = thread::spawn(move || {
            let mut requests = Vec::new();
            for reply in replies {
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut stream = loop {
                    match listener.accept() {
                        Ok((stream, _)) => break stream,
                        Err(error)
                            if error.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(5))
                        }
                        Err(error) => return Err(format!("Fixture accept failed: {error}")),
                    }
                };
                requests.push(Read(&mut stream)?);
                stream
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .map_err(|error| error.to_string())?;
                write!(stream,"HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nX-Request-Id: fixture-request\r\nConnection: close\r\n\r\n",
                    reply.status,reply.contentType,reply.body.len()).map_err(|error|error.to_string())?;
                stream
                    .write_all(&reply.body)
                    .map_err(|error| error.to_string())?;
                stream.flush().map_err(|error| error.to_string())?;
            }
            Ok(requests)
        });
        Ok(Self {
            baseUrl: format!("http://{address}/v1"),
            worker,
        })
    }

    fn Client(&self) -> Result<Client, Error> {
        Client::New(
            Config::New("fixture")?
                .WithBaseUrl(&self.baseUrl)?
                .WithMaxRetries(0)?,
        )
    }

    fn Finish(self) -> Result<Vec<Captured>, Box<dyn StdError>> {
        self.worker
            .join()
            .map_err(|_| "Fixture worker panicked")?
            .map_err(Into::into)
    }
}

fn EmbeddingFixture(data: Value) -> Value {
    json!({"model":"fixture-model","object":"list","data":data,"usage":{"prompt_tokens":2,"total_tokens":2}})
}

fn FileFixture(status: &str) -> Value {
    json!({"id":"file_fixture","object":"file","bytes":5,"created_at":1,"filename":"fixture.bin",
        "purpose":"assistants","status":status,"expires_at":100,"status_details":null})
}

fn UploadFixture(status: &str, bytes: u64) -> Value {
    json!({"id":"upload_fixture","object":"upload","bytes":bytes,"created_at":1,"expires_at":100,
        "filename":"fixture.bin","purpose":"batch","status":status})
}

fn PartFixture(id: &str, uploadId: &str) -> Value {
    json!({"id":id,"object":"upload.part","created_at":1,"upload_id":uploadId})
}

fn BatchFixture(status: &str) -> Value {
    json!({"id":"batch_fixture","object":"batch","endpoint":"/v1/responses","input_file_id":"file_fixture",
        "completion_window":"24h","created_at":1,"status":status,
        "request_counts":{"completed":1,"failed":0,"total":2},"usage":{"input_tokens":2,"output_tokens":3,"total_tokens":5,
        "input_tokens_details":{"cached_tokens":1},"output_tokens_details":{"reasoning_tokens":0}}})
}

#[tokio::test]
async fn EmbeddingsDefaultAndExplicitEncoding() -> TestResult {
    let encoded = STANDARD.encode([0.25f32.to_le_bytes(), (-1.5f32).to_le_bytes()].concat());
    let fixture = Scripted::New(vec![
        Reply::Json(EmbeddingFixture(json!([
            {"embedding":encoded,"index":0,"object":"embedding"},
            {"embedding":[1,9007199254740993u64],"index":1,"object":"embedding"}
        ]))),
        Reply::Json(EmbeddingFixture(
            json!([{"embedding":"abc","index":0,"object":"embedding"}]),
        )),
        Reply::Json(EmbeddingFixture(
            json!([{"embedding":[],"index":0,"object":"embedding"}]),
        )),
        Reply::Json(EmbeddingFixture(Value::Null)),
    ])?;
    let client = fixture.Client()?;
    let mut request = EmbeddingCreateRequest::New("fixture-model", "hello");
    request.dimensions = Some(2);
    request.user = Some("fixture-user".into());
    let response = client.Embeddings().Create(&request).await?;
    assert_eq!(response.data[0].embedding.ToFloats()?, vec![0.25, -1.5]);
    assert_eq!(
        serde_json::to_value(&response.data[1].embedding)?,
        json!([1, 9007199254740993u64])
    );
    request.encodingFormat = Some(EmbeddingEncoding::Base64);
    let explicit = client.Embeddings().Create(&request).await?;
    assert_eq!(
        explicit.data[0].embedding,
        EmbeddingVector::Base64("abc".into())
    );
    request.encodingFormat = Some(EmbeddingEncoding::Float);
    request.input = EmbeddingInput::TokenBatches(vec![vec![1, 2], vec![3]]);
    assert!(
        client.Embeddings().Create(&request).await?.data[0]
            .embedding
            .ToFloats()?
            .is_empty()
    );
    let raw = client.Embeddings().CreateRaw(&request).await?;
    assert!(raw.Parse::<Value>()?["data"].is_null());
    let calls = fixture.Finish()?;
    for item in &calls {
        item.Route("POST", "/v1/embeddings")?;
    }
    assert_eq!(
        calls[0].Json()?,
        json!({"model":"fixture-model","input":"hello","dimensions":2,"user":"fixture-user","encoding_format":"base64"})
    );
    assert_eq!(calls[1].Json()?["encoding_format"], "base64");
    assert_eq!(calls[2].Json()?["encoding_format"], "float");
    assert_eq!(calls[2].Json()?["input"], json!([[1, 2], [3]]));
    Ok(())
}

#[tokio::test]
async fn EmbeddingsInvalidDefaultResponse() -> TestResult {
    let fixture = Scripted::New(vec![
        Reply::Json(EmbeddingFixture(json!([]))),
        Reply::Json(EmbeddingFixture(
            json!([{"embedding":"abc","index":0,"object":"embedding"}]),
        )),
    ])?;
    let client = fixture.Client()?;
    let request = EmbeddingCreateRequest::New("fixture-model", "hello");
    assert!(matches!(
        client.Embeddings().Create(&request).await,
        Err(Error::InvalidResponse("No embedding data received"))
    ));
    assert!(matches!(
        client.Embeddings().Create(&request).await,
        Err(Error::InvalidResponse("Invalid embedding base64"))
    ));
    assert_eq!(fixture.Finish()?.len(), 2);
    Ok(())
}

#[tokio::test]
async fn ModerationsTextAndMultimodal() -> TestResult {
    let response = json!({"id":"mod_fixture","model":"fixture","results":[{"flagged":false,
        "categories":{"harassment/threatening":false,"illicit":null,"self-harm":false},
        "category_scores":{"harassment/threatening":0.02,"self-harm":0.01},
        "category_applied_input_types":{"harassment/threatening":["text"]}}]});
    let fixture = Scripted::New(vec![Reply::Json(response.clone()), Reply::Json(response)])?;
    let client = fixture.Client()?;
    let first = client
        .Moderations()
        .Create(&ModerationCreateRequest::New("hello"))
        .await?;
    assert_eq!(
        first.results[0].Category("harassment/threatening"),
        Some(false)
    );
    assert_eq!(first.results[0].Category("illicit"), None);
    let request = ModerationCreateRequest {
        model: Some("fixture".into()),
        input: ModerationInput::MultiModal(vec![
            ModerationPart::Text {
                text: "hello".into(),
            },
            ModerationPart::Image {
                imageUrl: ModerationImageUrl {
                    url: "https://example.invalid/fixture.png".into(),
                },
            },
        ]),
    };
    assert_eq!(
        client.Moderations().Create(&request).await?.results[0].categoryScores["self-harm"],
        0.01
    );
    let calls = fixture.Finish()?;
    for item in &calls {
        item.Route("POST", "/v1/moderations")?;
    }
    assert_eq!(calls[0].Json()?, json!({"input":"hello"}));
    assert_eq!(
        calls[1].Json()?,
        json!({"model":"fixture","input":[{"type":"text","text":"hello"},{"type":"image_url","image_url":{"url":"https://example.invalid/fixture.png"}}]})
    );
    Ok(())
}

#[tokio::test]
async fn FilesMultipartRetrieveListDelete() -> TestResult {
    let bytes = vec![0, 13, 10, 255, 42];
    let fixture = Scripted::New(vec![
        Reply::Json(FileFixture("uploaded")),
        Reply::Json(FileFixture("processed")),
        Reply::Json(json!({"has_more":true,"last_id":"opaque","data":[FileFixture("processed")]})),
        Reply::Json(json!({"id":"file_fixture","object":"file","deleted":true})),
    ])?;
    let client = fixture.Client()?;
    let request = FileCreateRequest {
        expiresAfter: Some(ExpiresAfter::FromCreation(3600)),
        ..FileCreateRequest::New(
            FileData::New("fixture.bin", bytes.clone()).WithMimeType("application/octet-stream"),
            FilePurpose::Assistants,
        )
    };
    assert_eq!(client.Files().Create(request).await?.bytes, 5);
    assert_eq!(
        client.Files().Retrieve("file/fixture").await?.status,
        "processed"
    );
    let query = FileListQuery {
        page: CursorQuery {
            after: Some("after".into()),
            limit: Some(0),
            order: Some(PageOrder::Asc),
        },
        purpose: Some("assistants".into()),
    };
    assert_eq!(
        client.Files().List(&query).await?.NextAfter()?,
        Some("file_fixture")
    );
    assert!(client.Files().Delete("file_fixture").await?.deleted);
    let calls = fixture.Finish()?;
    calls[0].Route("POST", "/v1/files")?;
    let parts = calls[0].Multipart()?;
    assert_eq!(parts.len(), 4);
    for (part, name, value) in [
        (&parts[0], "purpose", b"assistants".as_slice()),
        (&parts[1], "expires_after[anchor]", b"created_at".as_slice()),
        (&parts[2], "expires_after[seconds]", b"3600".as_slice()),
    ] {
        assert!(part.headers.contains(&format!("name=\"{name}\"")));
        assert_eq!(part.bytes, value);
    }
    assert!(
        parts[3]
            .headers
            .contains("name=\"file\"; filename=\"fixture.bin\"")
    );
    assert!(
        parts[3]
            .headers
            .to_ascii_lowercase()
            .contains("content-type: application/octet-stream")
    );
    assert_eq!(parts[3].bytes, bytes);
    calls[1].Route("GET", "/v1/files/file%2Ffixture")?;
    calls[2].Route("GET", "/v1/files")?;
    assert_eq!(
        calls[2].Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into()),
            ("order".into(), "asc".into()),
            ("purpose".into(), "assistants".into())
        ]
    );
    calls[3].Route("DELETE", "/v1/files/file_fixture")?;
    Ok(())
}

#[tokio::test]
#[allow(deprecated)]
async fn FilesBinaryRawStreamAndDeprecatedText() -> TestResult {
    let bytes = vec![0, 255, 13, 10, 10, 127];
    let fixture = Scripted::New(vec![
        Reply::Binary(bytes.clone()),
        Reply::Binary(bytes.clone()),
        Reply::Binary(b"hello".to_vec()),
    ])?;
    let client = fixture.Client()?;
    let raw = client.Files().Content("file_fixture").await?;
    assert_eq!(raw.Body(), bytes);
    assert_eq!(raw.RequestId().as_deref(), Some("fixture-request"));
    assert_eq!(
        raw.Headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/octet-stream")
    );
    let mut stream = client.Files().OpenContent("file_fixture").await?;
    let mut collected = Vec::new();
    while let Some(chunk) = stream.Next().await? {
        collected.extend(chunk);
    }
    assert_eq!(collected, bytes);
    assert_eq!(stream.BytesRead(), bytes.len());
    assert!(stream.IsClosed());
    assert_eq!(stream.RequestId().as_deref(), Some("fixture-request"));
    assert_eq!(
        client.Files().RetrieveContent("file_fixture").await?,
        "hello"
    );
    let calls = fixture.Finish()?;
    assert_eq!(calls.len(), 3);
    for item in &calls {
        item.Route("GET", "/v1/files/file_fixture/content")?;
    }
    calls[0].BinaryAccept();
    calls[1].BinaryAccept();
    assert_eq!(
        calls[2].headers.get("accept").map(String::as_str),
        Some("application/json")
    );
    Ok(())
}

#[tokio::test]
async fn FilesProcessingPollTerminalAndBounded() -> TestResult {
    let fixture = Scripted::New(vec![
        Reply::Json(FileFixture("uploaded")),
        Reply::Json(FileFixture("processed")),
        Reply::Json(FileFixture("error")),
        Reply::Json(FileFixture("deleted")),
        Reply::Json(FileFixture("uploaded")),
    ])?;
    let client = fixture.Client()?;
    let options = FileWaitOptions {
        pollInterval: Duration::ZERO,
        maxWait: Duration::from_secs(2),
        maxPolls: 3,
    };
    assert_eq!(
        client
            .Files()
            .WaitForProcessing("file_fixture", options)
            .await?
            .status,
        "processed"
    );
    assert_eq!(
        client
            .Files()
            .WaitForProcessing("file_fixture", options)
            .await?
            .status,
        "error"
    );
    assert_eq!(
        client
            .Files()
            .WaitForProcessing("file_fixture", options)
            .await?
            .status,
        "deleted"
    );
    let limited = FileWaitOptions {
        maxPolls: 1,
        ..options
    };
    assert!(matches!(
        client
            .Files()
            .WaitForProcessing("file_fixture", limited)
            .await,
        Err(Error::Transport(TransportKind::Timeout))
    ));
    let calls = fixture.Finish()?;
    assert_eq!(calls.len(), 5);
    for call in &calls {
        call.Route("GET", "/v1/files/file_fixture")?;
    }
    Ok(())
}

#[tokio::test]
async fn UploadsCreatePartsCompleteCancel() -> TestResult {
    let fixture = Scripted::New(vec![
        Reply::Json(UploadFixture("pending", 4)),
        Reply::Json(PartFixture("part_1", "upload_fixture")),
        Reply::Json(UploadFixture("completed", 4)),
        Reply::Json(UploadFixture("cancelled", 4)),
    ])?;
    let client = fixture.Client()?;
    let request = UploadCreateRequest {
        expiresAfter: Some(ExpiresAfter::FromCreation(3600)),
        ..UploadCreateRequest::New(
            4,
            "fixture.bin",
            "application/octet-stream",
            FilePurpose::Batch,
        )
    };
    assert_eq!(
        client.Uploads().Create(&request).await?.id,
        "upload_fixture"
    );
    let bytes = vec![1, 0, 255, 2];
    assert_eq!(
        client
            .Uploads()
            .Parts()
            .Create(
                "upload_fixture",
                FileData::New("part.bin", bytes.clone()).WithMimeType("application/octet-stream")
            )
            .await?
            .id,
        "part_1"
    );
    let complete = UploadCompleteRequest {
        partIds: vec!["part_1".into()],
        md5: Some("fixture-md5".into()),
    };
    assert_eq!(
        client
            .Uploads()
            .Complete("upload_fixture", &complete)
            .await?
            .status,
        "completed"
    );
    assert_eq!(
        client.Uploads().Cancel("upload_fixture").await?.status,
        "cancelled"
    );
    let calls = fixture.Finish()?;
    calls[0].Route("POST", "/v1/uploads")?;
    assert_eq!(
        calls[0].Json()?,
        json!({"bytes":4,"filename":"fixture.bin","mime_type":"application/octet-stream","purpose":"batch","expires_after":{"anchor":"created_at","seconds":3600}})
    );
    calls[1].Route("POST", "/v1/uploads/upload_fixture/parts")?;
    let parts = calls[1].Multipart()?;
    assert_eq!(parts.len(), 1);
    assert!(
        parts[0]
            .headers
            .contains("name=\"data\"; filename=\"part.bin\"")
    );
    assert_eq!(parts[0].bytes, bytes);
    calls[2].Route("POST", "/v1/uploads/upload_fixture/complete")?;
    assert_eq!(
        calls[2].Json()?,
        json!({"part_ids":["part_1"],"md5":"fixture-md5"})
    );
    calls[3].Route("POST", "/v1/uploads/upload_fixture/cancel")?;
    assert!(calls[3].body.is_empty());
    Ok(())
}

#[tokio::test]
async fn ChunkUploadOrderedBinaryParts() -> TestResult {
    let fixture = Scripted::New(vec![
        Reply::Json(UploadFixture("pending", 5)),
        Reply::Json(PartFixture("z", "upload_fixture")),
        Reply::Json(PartFixture("a", "upload_fixture")),
        Reply::Json(PartFixture("m", "upload_fixture")),
        Reply::Json(UploadFixture("completed", 5)),
    ])?;
    let client = fixture.Client()?;
    let request = UploadCreateRequest::New(
        5,
        "fixture.bin",
        "application/octet-stream",
        FilePurpose::Batch,
    );
    let bytes = vec![0, 255, 13, 10, 42];
    let response = client
        .Uploads()
        .UploadBytesChunked(
            &request,
            &bytes,
            ChunkUploadOptions {
                partSize: 2,
                maxParts: 3,
                md5: None,
            },
        )
        .await?;
    assert_eq!(response.status, "completed");
    let calls = fixture.Finish()?;
    assert_eq!(calls.len(), 5);
    calls[0].Route("POST", "/v1/uploads")?;
    for (index, chunk) in bytes.chunks(2).enumerate() {
        let call = &calls[index + 1];
        call.Route("POST", "/v1/uploads/upload_fixture/parts")?;
        let parts = call.Multipart()?;
        assert_eq!(parts.len(), 1);
        assert!(
            parts[0]
                .headers
                .contains("name=\"data\"; filename=\"upload\"")
        );
        assert!(
            parts[0]
                .headers
                .to_ascii_lowercase()
                .contains("content-type: application/octet-stream")
        );
        assert_eq!(parts[0].bytes, chunk);
    }
    calls[4].Route("POST", "/v1/uploads/upload_fixture/complete")?;
    assert_eq!(calls[4].Json()?, json!({"part_ids":["z","a","m"]}));
    Ok(())
}

#[tokio::test]
async fn ChunkUploadFailureRetainsPartialIdsAndNeverCancels() -> TestResult {
    let fixture = Scripted::New(vec![
        Reply::Json(UploadFixture("pending", 4)),
        Reply::Json(PartFixture("accepted", "upload_fixture")),
        Reply::Failure(),
    ])?;
    let client = fixture.Client()?;
    let request = UploadCreateRequest::New(
        4,
        "fixture.bin",
        "application/octet-stream",
        FilePurpose::Batch,
    );
    let result = client
        .Uploads()
        .UploadBytesChunked(
            &request,
            &[1, 2, 3, 4],
            ChunkUploadOptions {
                partSize: 2,
                maxParts: 2,
                md5: None,
            },
        )
        .await;
    let failure = result.err().ok_or("Expected partial failure")?;
    assert_eq!(failure.stage, UploadStage::Part { index: 1 });
    assert_eq!(failure.uploadId.as_deref(), Some("upload_fixture"));
    assert_eq!(failure.completedPartIds, vec!["accepted"]);
    assert!(matches!(failure.error.as_ref(),Error::Api(error) if error.status.as_u16()==500));
    let calls = fixture.Finish()?;
    assert_eq!(calls.len(), 3);
    calls[2].Route("POST", "/v1/uploads/upload_fixture/parts")?;
    Ok(())
}

#[tokio::test]
async fn ChunkUploadMismatchedPartIdentityStopsBeforeCompletion() -> TestResult {
    let fixture = Scripted::New(vec![
        Reply::Json(UploadFixture("pending", 2)),
        Reply::Json(PartFixture("wrong", "other_upload")),
    ])?;
    let client = fixture.Client()?;
    let request = UploadCreateRequest::New(
        2,
        "fixture.bin",
        "application/octet-stream",
        FilePurpose::Batch,
    );
    let failure = client
        .Uploads()
        .UploadBytesChunked(
            &request,
            &[1, 2],
            ChunkUploadOptions {
                partSize: 2,
                maxParts: 1,
                md5: None,
            },
        )
        .await
        .err()
        .ok_or("Expected identity failure")?;
    assert_eq!(failure.stage, UploadStage::Part { index: 0 });
    assert!(failure.completedPartIds.is_empty());
    assert!(matches!(failure.error.as_ref(), Error::InvalidResponse(_)));
    assert_eq!(fixture.Finish()?.len(), 2);
    Ok(())
}

#[tokio::test]
async fn BatchesCreateRetrieveListCancel() -> TestResult {
    let fixture = Scripted::New(vec![
        Reply::Json(BatchFixture("validating")),
        Reply::Json(BatchFixture("in_progress")),
        Reply::Json(json!({"has_more":true,"data":[BatchFixture("in_progress")]})),
        Reply::Json(BatchFixture("cancelling")),
    ])?;
    let client = fixture.Client()?;
    let request = BatchCreateRequest {
        metadata: Optional::Null,
        outputExpiresAfter: Some(ExpiresAfter::FromCreation(3600)),
        ..BatchCreateRequest::New("file_fixture", BatchEndpoint::Responses)
    };
    assert_eq!(
        client.Batches().Create(&request).await?.status,
        "validating"
    );
    let batch = client.Batches().Retrieve("batch/fixture").await?;
    assert_eq!(batch.requestCounts.map(|counts| counts.total), Some(2));
    assert_eq!(batch.usage.map(|usage| usage.totalTokens), Some(5));
    let page = client
        .Batches()
        .List(&BatchListQuery {
            after: Some("cursor".into()),
            limit: Some(0),
        })
        .await?;
    assert_eq!(page.NextAfter()?, Some("batch_fixture"));
    assert_eq!(
        client.Batches().Cancel("batch_fixture").await?.status,
        "cancelling"
    );
    let calls = fixture.Finish()?;
    calls[0].Route("POST", "/v1/batches")?;
    assert_eq!(
        calls[0].Json()?,
        json!({"input_file_id":"file_fixture","endpoint":"/v1/responses","completion_window":"24h",
        "metadata":null,"output_expires_after":{"anchor":"created_at","seconds":3600}})
    );
    calls[1].Route("GET", "/v1/batches/batch%2Ffixture")?;
    calls[2].Route("GET", "/v1/batches")?;
    assert_eq!(
        calls[2].Query()?,
        vec![
            ("after".into(), "cursor".into()),
            ("limit".into(), "0".into())
        ]
    );
    calls[3].Route("POST", "/v1/batches/batch_fixture/cancel")?;
    Ok(())
}

#[tokio::test]
async fn DataMediaPreflightRejectsWithoutDispatch() -> TestResult {
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithMaxRetries(0)?,
    )?;
    let request = UploadCreateRequest::New(
        10,
        "fixture.bin",
        "application/octet-stream",
        FilePurpose::Batch,
    );
    let failure = client
        .Uploads()
        .UploadBytesChunked(&request, &[1, 2], ChunkUploadOptions::default())
        .await
        .err()
        .ok_or("Expected size failure")?;
    assert_eq!(failure.stage, UploadStage::Validate);
    assert!(failure.uploadId.is_none());
    let limitedClient = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithMaxRetries(0)?
            .WithMaxUploadBytes(34)?,
    )?;
    let boundedRequest = UploadCreateRequest::New(
        2,
        "fixture.bin",
        "application/octet-stream",
        FilePurpose::Batch,
    );
    let tooLarge = limitedClient
        .Uploads()
        .UploadBytesChunked(
            &boundedRequest,
            &[1, 2],
            ChunkUploadOptions {
                partSize: 2,
                maxParts: 1,
                md5: None,
            },
        )
        .await
        .err()
        .ok_or("Expected configured limit failure")?;
    assert_eq!(tooLarge.stage, UploadStage::Validate);
    assert!(tooLarge.uploadId.is_none());
    assert!(matches!(tooLarge.error.as_ref(), Error::InvalidRequest(_)));
    assert!(matches!(failure.error.as_ref(), Error::InvalidRequest(_)));
    assert!(matches!(
        client.Files().OpenContent("").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .Uploads()
            .Parts()
            .Create("", FileData::New("part", vec![1]))
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .Files()
            .WaitForProcessing(
                "file",
                FileWaitOptions {
                    maxPolls: 0,
                    ..FileWaitOptions::default()
                }
            )
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client.Batches().Cancel("..").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .Embeddings()
            .Create(&EmbeddingCreateRequest::New("", "hello"))
            .await,
        Err(Error::InvalidRequest(_))
    ));
    Ok(())
}
