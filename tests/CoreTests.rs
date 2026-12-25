use openai::{
    ApiErrorKind, Client, Config, Error, PageCursor, RequestOptions, RunBounded, TransportKind,
};
use reqwest::{Method, StatusCode};
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
    time::timeout,
};

struct Observed {
    requestLine: String,
    headers: std::collections::HashMap<String, String>,
    body: Vec<u8>,
}

struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
    delay: Duration,
    fragment: bool,
}

impl Reply {
    fn New(status: u16, body: &str) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", "application/json".into())],
            body: body.as_bytes().to_vec(),
            delay: Duration::ZERO,
            fragment: false,
        }
    }

    fn Header(mut self, name: &'static str, value: &str) -> Self {
        self.headers
            .retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
        self.headers.push((name, value.into()));
        self
    }
}

async fn ReadRequest(socket: &mut TcpStream) -> Observed {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 4096];
    let headerEnd = loop {
        if let Some(index) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
            break index + 4;
        }
        let count = socket.read(&mut buffer).await.unwrap();
        assert!(count > 0 && bytes.len() < 64 * 1024);
        bytes.extend_from_slice(&buffer[..count]);
    };
    let head = std::str::from_utf8(&bytes[..headerEnd]).unwrap();
    let mut lines = head.split("\r\n");
    let requestLine = lines.next().unwrap().to_owned();
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
        .collect::<std::collections::HashMap<_, _>>();
    let length = headers
        .get("content-length")
        .map(|s| s.parse::<usize>().unwrap())
        .unwrap_or(0);
    assert!(length < 1024 * 1024);
    while bytes.len() < headerEnd + length {
        let count = socket.read(&mut buffer).await.unwrap();
        assert!(count > 0);
        bytes.extend_from_slice(&buffer[..count]);
    }
    Observed {
        requestLine,
        headers,
        body: bytes[headerEnd..headerEnd + length].to_vec(),
    }
}

async fn StartServer(replies: Vec<Reply>) -> (String, JoinHandle<Vec<Observed>>) {
    StartServerWithTrace(replies, None).await
}
type DispatchTrace = Arc<std::sync::Mutex<Vec<&'static str>>>;
async fn StartServerWithTrace(
    replies: Vec<Reply>,
    trace: Option<DispatchTrace>,
) -> (String, JoinHandle<Vec<Observed>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let mut records = Vec::new();
        for reply in replies {
            let (mut socket, _) = timeout(Duration::from_secs(5), listener.accept())
                .await
                .unwrap()
                .unwrap();
            let record = timeout(Duration::from_secs(5), ReadRequest(&mut socket))
                .await
                .unwrap();
            records.push(record);
            if let Some(trace) = &trace {
                trace.lock().unwrap().push("send");
            }
            if !reply.delay.is_zero() {
                tokio::time::sleep(reply.delay).await;
            }
            let mut head = format!(
                "HTTP/1.1 {} fixture\r\nConnection: close\r\nContent-Length: {}\r\n",
                reply.status,
                reply.body.len()
            );
            for (name, value) in reply.headers {
                head.push_str(&format!("{name}: {value}\r\n"));
            }
            head.push_str("\r\n");
            if socket.write_all(head.as_bytes()).await.is_ok() {
                if reply.fragment {
                    for byte in reply.body {
                        if socket.write_all(&[byte]).await.is_err() {
                            break;
                        }
                    }
                } else {
                    let _ = socket.write_all(&reply.body).await;
                }
            }
            let _ = socket.shutdown().await;
        }
        records
    });
    (format!("http://{address}/v1"), task)
}

async fn Observations(task: JoinHandle<Vec<Observed>>) -> Vec<Observed> {
    timeout(Duration::from_secs(6), task)
        .await
        .unwrap()
        .unwrap()
}

fn LocalClient(base: &str) -> Client {
    Client::New(
        Config::New("fixture-token")
            .unwrap()
            .WithBaseUrl(base)
            .unwrap()
            .WithTimeout(Duration::from_secs(3))
            .unwrap(),
    )
    .unwrap()
}

#[tokio::test]
async fn RawRequestAuthQueryJsonAndMetadata() {
    let (base, server) = StartServer(vec![
        Reply::New(200, r#"{"object":"ok","value":3}"#).Header("X-Request-ID", "request-fixture"),
    ])
    .await;
    let config = Config::New("fixture-token")
        .unwrap()
        .WithBaseUrl(&base)
        .unwrap()
        .WithOrganization("org-test")
        .unwrap()
        .WithProject("proj-test")
        .unwrap();
    let client = Client::New(config).unwrap();
    let options = RequestOptions::New()
        .WithHeader("X-Custom-Test", "custom")
        .unwrap();
    let result = client
        .RequestRawWithOptions(
            Method::POST,
            "responses",
            &[("include[]", "one two"), ("include[]", "x")],
            Some(&json!({"model":"test","input":"hello"})),
            &options,
        )
        .await
        .unwrap();
    assert_eq!(result.status, StatusCode::OK);
    assert_eq!(result.RequestId().as_deref(), Some("request-fixture"));
    assert_eq!(
        result.Parse::<Value>().unwrap(),
        json!({"object":"ok","value":3})
    );
    assert!(!format!("{client:?}").contains("fixture-token"));
    assert!(!format!("{result:?}").contains("object"));
    let request = &Observations(server).await[0];
    assert_eq!(
        request.requestLine,
        "POST /v1/responses?include%5B%5D=one+two&include%5B%5D=x HTTP/1.1"
    );
    assert_eq!(request.headers["authorization"], "Bearer fixture-token");
    assert_eq!(request.headers["openai-organization"], "org-test");
    assert_eq!(request.headers["openai-project"], "proj-test");
    assert_eq!(request.headers["x-custom-test"], "custom");
    assert_eq!(request.headers["x-stainless-lang"], "rust");
    assert_eq!(
        serde_json::from_slice::<Value>(&request.body).unwrap(),
        json!({"model":"test","input":"hello"})
    );
}

#[tokio::test]
async fn RetrySafeReadAndOptInMutation() {
    let (base, server) = StartServer(vec![
        Reply::New(429, r#"{"error":{"message":"rate"}}"#).Header("Retry-After-Ms", "0"),
        Reply::New(200, r#"{"ok":true}"#),
    ])
    .await;
    let client = LocalClient(&base);
    let value: Value = client
        .Request(Method::GET, "models", &[], None)
        .await
        .unwrap();
    assert_eq!(value, json!({"ok":true}));
    let records = Observations(server).await;
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].requestLine, records[1].requestLine);

    let (base, server) = StartServer(vec![
        Reply::New(
            500,
            r#"{"error":{"message":"private diagnostic","type":"api_error","code":"x"}}"#,
        )
        .Header("Retry-After-Ms", "0")
        .Header("X-Request-ID", "request-error"),
    ])
    .await;
    let result: Result<Value, _> = LocalClient(&base)
        .Request(
            Method::POST,
            "responses",
            &[],
            Some(&json!({"input":"hello"})),
        )
        .await;
    let error = result.unwrap_err();
    assert!(!format!("{error:?}").contains("private diagnostic"));
    assert!(!error.to_string().contains("private diagnostic"));
    let Error::Api(api) = error else {
        panic!("expected typed API error");
    };
    assert_eq!(api.Kind(), ApiErrorKind::Server);
    assert_eq!(api.requestId.as_deref(), Some("request-error"));
    assert_eq!(
        api.details.as_ref().unwrap().message.as_deref(),
        Some("private diagnostic")
    );
    assert!(!api.Body().is_empty());
    assert_eq!(Observations(server).await.len(), 1);

    let (base, server) = StartServer(vec![
        Reply::New(409, "{}").Header("Retry-After", "0"),
        Reply::New(200, "{}"),
    ])
    .await;
    let options = RequestOptions::New()
        .WithIdempotencyKey("stable-fixture")
        .unwrap();
    let _: Value = LocalClient(&base)
        .RequestWithOptions(
            Method::POST,
            "responses",
            &[],
            Some(&json!({"input":"same"})),
            &options,
        )
        .await
        .unwrap();
    let records = Observations(server).await;
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].body, records[1].body);
    assert!(
        records
            .iter()
            .all(|request| request.headers["idempotency-key"] == "stable-fixture")
    );
}

#[tokio::test]
async fn RejectRedirectAndHonorRetryVeto() {
    let (base, server) = StartServer(vec![
        Reply::New(302, "").Header("Location", "https://example.invalid/never-follow"),
    ])
    .await;
    let result: Result<Value, _> = LocalClient(&base)
        .Request(Method::GET, "models", &[], None)
        .await;
    assert!(matches!(result, Err(Error::Api(api)) if api.Kind()==ApiErrorKind::Redirect));
    assert_eq!(Observations(server).await.len(), 1);

    let (base, server) = StartServer(vec![
        Reply::New(503, "{}").Header("X-Should-Retry", "false"),
    ])
    .await;
    let result: Result<Value, _> = LocalClient(&base)
        .Request(Method::GET, "models", &[], None)
        .await;
    assert!(matches!(result, Err(Error::Api(api)) if api.status.as_u16()==503));
    assert_eq!(Observations(server).await.len(), 1);
}

#[tokio::test]
async fn BoundedResponseDecodeEmptyAndDeadline() {
    let (base, server) = StartServer(vec![Reply::New(200, "123456789")]).await;
    let client = Client::New(
        Config::New("fixture-token")
            .unwrap()
            .WithBaseUrl(&base)
            .unwrap()
            .WithMaxResponseBytes(8)
            .unwrap(),
    )
    .unwrap();
    let result: Result<Value, _> = client.Request(Method::GET, "models", &[], None).await;
    assert!(matches!(
        result,
        Err(Error::ResponseTooLarge { limit: 8, .. })
    ));
    Observations(server).await;

    let (base, server) = StartServer(vec![
        Reply::New(200, "not-json").Header("X-Request-ID", "bad-json"),
        Reply::New(204, ""),
    ])
    .await;
    let client = LocalClient(&base);
    let result: Result<Value, _> = client.Request(Method::GET, "models", &[], None).await;
    assert!(matches!(result, Err(Error::Json{requestId:Some(id),..}) if id=="bad-json"));
    client
        .Request::<()>(Method::DELETE, "responses/item", &[], None)
        .await
        .unwrap();
    assert_eq!(Observations(server).await.len(), 2);

    let mut reply = Reply::New(200, "{}");
    reply.delay = Duration::from_millis(120);
    let (base, server) = StartServer(vec![reply]).await;
    let options = RequestOptions::New()
        .WithMaxRetries(0)
        .unwrap()
        .WithTimeout(Duration::from_millis(20))
        .unwrap();
    let result: Result<Value, _> = LocalClient(&base)
        .RequestWithOptions(Method::GET, "models", &[], None, &options)
        .await;
    assert!(matches!(
        result,
        Err(Error::Transport(TransportKind::Timeout))
    ));
    Observations(server).await;
}

#[tokio::test]
async fn NamedSseEventsAndJsonDone() {
    let mut reply = Reply::New(
        200,
        "id: one\r\nevent: ping\r\n\r\nevent: item\ndata: {\ndata: \"text\":\"à¸ªà¸§à¸±à¸ªà¸”à¸µ\"}\n\ndata: [DONE]\n\n",
    );
    reply = reply.Header("Content-Type", "text/event-stream; charset=utf-8");
    reply.fragment = true;
    let (base, server) = StartServer(vec![reply]).await;
    let client = LocalClient(&base);
    let mut stream = client
        .Open(
            Method::POST,
            "responses",
            &[],
            Some(&json!({"stream":true})),
        )
        .await
        .unwrap();
    let ping = stream.Next().await.unwrap().unwrap();
    assert_eq!(ping.eventType.as_deref(), Some("ping"));
    assert_eq!(ping.id.as_deref(), Some("one"));
    assert_eq!(ping.data, "");
    let event = stream.Next().await.unwrap().unwrap();
    assert_eq!(event.eventType.as_deref(), Some("item"));
    assert_eq!(event.id.as_deref(), Some("one"));
    assert_eq!(
        serde_json::from_str::<Value>(&event.data).unwrap(),
        json!({"text":"à¸ªà¸§à¸±à¸ªà¸”à¸µ"})
    );
    assert!(stream.NextJson::<Value>().await.unwrap().is_none());
    assert!(stream.IsClosed());
    assert!(stream.Next().await.unwrap().is_none());
    let records = Observations(server).await;
    assert_eq!(records[0].headers["accept"], "text/event-stream");
}

#[tokio::test]
async fn SseBudgetsInvalidJsonAndMime() {
    let (base, server) = StartServer(vec![
        Reply::New(200, "data: wrong\n\n").Header("Content-Type", "text/event-stream"),
    ])
    .await;
    let mut stream = LocalClient(&base)
        .Open(Method::GET, "responses/id", &[], None)
        .await
        .unwrap();
    assert!(matches!(
        stream.NextJson::<Value>().await,
        Err(Error::Json { .. })
    ));
    assert!(stream.IsClosed());
    assert!(matches!(stream.Next().await, Err(Error::StreamProtocol(_))));
    Observations(server).await;

    let (base, server) = StartServer(vec![
        Reply::New(200, "data: 123456789\n\n").Header("Content-Type", "text/event-stream"),
    ])
    .await;
    let client = Client::New(
        Config::New("fixture-token")
            .unwrap()
            .WithBaseUrl(&base)
            .unwrap()
            .WithMaxStreamEventBytes(8)
            .unwrap(),
    )
    .unwrap();
    let mut stream = client
        .Open(Method::GET, "responses/id", &[], None)
        .await
        .unwrap();
    assert!(matches!(stream.Next().await, Err(Error::StreamProtocol(_))));
    assert!(stream.IsClosed());
    Observations(server).await;

    let (base, server) = StartServer(vec![Reply::New(200, "{}")]).await;
    assert!(matches!(
        LocalClient(&base)
            .Open(Method::GET, "responses/id", &[], None)
            .await,
        Err(Error::StreamProtocol(_))
    ));
    Observations(server).await;
}

#[test]
fn ConfigValidationAndCursorGuards() {
    for key in ["", " spaced", "line\nbreak", "no spaces"] {
        assert!(Config::New(key).is_err());
    }
    for url in [
        "http://example.com",
        "file:///v1",
        "https://user:password@example.test/v1",
        "https://example.test/v1?q=1",
        "https://example.test/#fragment",
    ] {
        assert!(
            Config::New("fixture").unwrap().WithBaseUrl(url).is_err(),
            "{url}"
        );
    }
    for name in [
        "Authorization",
        "Proxy-Authorization",
        "Host",
        "Cookie",
        "Content-Length",
        "openai-project",
    ] {
        assert!(
            RequestOptions::New().WithHeader(name, "unsafe").is_err(),
            "{name}"
        );
    }
    let mut cursor = PageCursor::New(3).unwrap();
    assert_eq!(
        cursor.Advance(Some("one"), true).unwrap().as_deref(),
        Some("one")
    );
    assert!(cursor.Advance(Some("one"), true).is_err());
    assert_eq!(cursor.Advance(Some("two"), true).unwrap(), None);
    let mut cursor = PageCursor::New(1).unwrap();
    assert!(cursor.Advance(Some("one"), true).is_err());
    let mut cursor = PageCursor::New(2).unwrap();
    assert_eq!(cursor.Advance(None, false).unwrap(), None);
}

#[tokio::test]
async fn BoundedConcurrencyPreservesOrderAndPeak() {
    let running = Arc::new(AtomicUsize::new(0));
    let peak = Arc::new(AtomicUsize::new(0));
    let output = RunBounded(vec![0u64, 1, 2, 3], 2, |index| {
        let running = running.clone();
        let peak = peak.clone();
        async move {
            let current = running.fetch_add(1, Ordering::SeqCst) + 1;
            peak.fetch_max(current, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(20 - 4 * index)).await;
            running.fetch_sub(1, Ordering::SeqCst);
            index
        }
    })
    .await
    .unwrap();
    assert_eq!(output, [0, 1, 2, 3]);
    assert_eq!(peak.load(Ordering::SeqCst), 2);
    assert_eq!(running.load(Ordering::SeqCst), 0);
    assert!(RunBounded(vec![1], 0, |x| async move { x }).await.is_err());
}

#[tokio::test]
async fn MultipartKeepsRepeatedFieldsAndBinaryBytes() {
    let (base, server) = StartServer(vec![Reply::New(200, r#"{"id":"file-a"}"#)]).await;
    let bytes = vec![0, 255, 13, 10, 128, 1];
    let body = openai::MultipartBody::New()
        .WithText("purpose", "assistants")
        .unwrap()
        .WithText("expires_after[anchor]", "created_at")
        .unwrap()
        .WithText("include[]", "one")
        .unwrap()
        .WithText("include[]", "two")
        .unwrap()
        .WithFile(
            "file",
            "fixture.bin",
            Some("application/octet-stream"),
            bytes.clone(),
        )
        .unwrap();
    assert_eq!(body.PartCount(), 5);
    assert!(!format!("{body:?}").contains("fixture.bin"));
    let value: Value = LocalClient(&base)
        .RequestMultipart(Method::POST, "files", &[], &body)
        .await
        .unwrap();
    assert_eq!(value["id"], "file-a");
    let records = Observations(server).await;
    let record = &records[0];
    assert_eq!(record.requestLine, "POST /v1/files HTTP/1.1");
    assert!(record.headers["content-type"].starts_with("multipart/form-data; boundary="));
    assert_eq!(record.headers["authorization"], "Bearer fixture-token");
    let wire = String::from_utf8_lossy(&record.body);
    assert!(wire.contains("name=\"purpose\"\r\n\r\nassistants"));
    assert!(wire.contains("name=\"expires_after[anchor]\"\r\n\r\ncreated_at"));
    let first = wire.find("name=\"include[]\"\r\n\r\none").unwrap();
    let second = wire.find("name=\"include[]\"\r\n\r\ntwo").unwrap();
    assert!(first < second);
    assert!(wire.contains("name=\"file\"; filename=\"fixture.bin\""));
    assert!(wire.contains("application/octet-stream"));
    assert!(record.body.windows(bytes.len()).any(|part| part == bytes));
}

#[tokio::test]
async fn MultipartDoesNotReplayUnlessExplicitlyAuthorized() {
    let body = openai::MultipartBody::New()
        .WithFile("data", "part.bin", None, vec![1, 0, 2])
        .unwrap();
    let (base, server) = StartServer(vec![
        Reply::New(500, r#"{"error":{"message":"retry"}}"#).Header("Retry-After-Ms", "0"),
    ])
    .await;
    let result: Result<Value, _> = LocalClient(&base)
        .RequestMultipart(Method::POST, "uploads/item/parts", &[], &body)
        .await;
    assert!(matches!(result, Err(Error::Api(api)) if api.status.as_u16()==500));
    assert_eq!(Observations(server).await.len(), 1);

    let (base, server) = StartServer(vec![
        Reply::New(500, "{}").Header("Retry-After-Ms", "0"),
        Reply::New(201, r#"{"id":"part-one"}"#),
    ])
    .await;
    let options = RequestOptions::New()
        .WithIdempotencyKey("fixture-stable-part")
        .unwrap();
    let result: Value = LocalClient(&base)
        .RequestMultipartWithOptions(Method::POST, "uploads/item/parts", &[], &body, &options)
        .await
        .unwrap();
    assert_eq!(result["id"], "part-one");
    let records = Observations(server).await;
    assert_eq!(records.len(), 2);
    for record in records {
        assert_eq!(record.headers["idempotency-key"], "fixture-stable-part");
        assert!(record.body.windows(3).any(|part| part == [1, 0, 2]));
        assert!(
            String::from_utf8_lossy(&record.body).contains("name=\"data\"; filename=\"part.bin\"")
        );
    }
}

#[tokio::test]
async fn MultipartRejectsUnsafeMetadataAndByteLimitsBeforeDispatch() {
    for filename in [
        "",
        "../secret",
        "folder\\file",
        "C:secret",
        "line\nbreak",
        "..",
    ] {
        assert!(
            openai::MultipartBody::New()
                .WithFile("file", filename, None, vec![1])
                .is_err(),
            "{filename}"
        );
    }
    assert!(
        openai::MultipartBody::New()
            .WithText("bad\"field", "data")
            .is_err()
    );
    assert!(
        openai::MultipartBody::New()
            .WithFile("file", "fixture", Some("x\r\nHeader: bad"), vec![1])
            .is_err()
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let client = Client::New(
        Config::New("fixture-token")
            .unwrap()
            .WithBaseUrl(&base)
            .unwrap()
            .WithMaxUploadBytes(12)
            .unwrap(),
    )
    .unwrap();
    let body = openai::MultipartBody::New()
        .WithFile("file", "fixture.bin", None, vec![1; 20])
        .unwrap();
    let result: Result<Value, _> = client
        .RequestMultipart(Method::POST, "files", &[], &body)
        .await;
    assert!(matches!(result, Err(Error::InvalidRequest(_))));
    let result: Result<Value, _> = client
        .RequestMultipart(Method::POST, "files", &[], &openai::MultipartBody::New())
        .await;
    assert!(matches!(result, Err(Error::InvalidRequest(_))));
    assert!(
        timeout(Duration::from_millis(35), listener.accept())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn BinaryRawAndOwnedStreamPreserveExactBytesAndMetadata() {
    let bytes = vec![0, 255, 128, 13, 10, 11, 90];
    let mut reply = Reply::New(200, "")
        .Header("Content-Type", "application/octet-stream")
        .Header("X-Request-ID", "binary-fixture");
    reply.body = bytes.clone();
    let mut streamReply = Reply::New(200, "")
        .Header("Content-Type", "application/octet-stream")
        .Header("X-Request-ID", "stream-fixture");
    streamReply.body = bytes.clone();
    streamReply.fragment = true;
    let (base, server) = StartServer(vec![reply, streamReply]).await;
    let client = LocalClient(&base);
    let raw = client
        .RequestBinary(Method::GET, "files/item/content", &[], None)
        .await
        .unwrap();
    assert_eq!(raw.Body(), &bytes);
    assert_eq!(raw.RequestId().as_deref(), Some("binary-fixture"));
    let mut stream = client
        .OpenBinary(Method::GET, "files/item/content", &[], None)
        .await
        .unwrap();
    assert_eq!(stream.Status(), StatusCode::OK);
    assert_eq!(stream.RequestId().as_deref(), Some("stream-fixture"));
    let mut received = vec![];
    while let Some(chunk) = stream.Next().await.unwrap() {
        received.extend(chunk);
    }
    assert_eq!(received, bytes);
    assert_eq!(stream.BytesRead(), bytes.len());
    assert!(stream.IsClosed());
    assert_eq!(stream.Next().await.unwrap(), None);
    let records = Observations(server).await;
    assert!(
        records
            .iter()
            .all(|record| record.headers["accept"] == "application/binary")
    );
}

#[tokio::test]
async fn BinaryStreamCumulativeLimitClosesOnUnknownLength() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let client = Client::New(
        Config::New("fixture-token")
            .unwrap()
            .WithBaseUrl(&base)
            .unwrap()
            .WithMaxDownloadBytes(7)
            .unwrap(),
    )
    .unwrap();
    let server = tokio::spawn(async move {
        let (mut socket, _) = timeout(Duration::from_secs(3), listener.accept())
            .await
            .unwrap()
            .unwrap();
        let req = ReadRequest(&mut socket).await;
        assert_eq!(req.headers["accept"], "application/binary");
        socket.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n").await.unwrap();
        tokio::time::sleep(Duration::from_millis(15)).await;
        let _ = socket.write_all(b"6\r\ndefghi\r\n0\r\n\r\n").await;
        let _ = socket.shutdown().await;
    });
    let mut stream = client
        .OpenBinary(Method::GET, "files/item/content", &[], None)
        .await
        .unwrap();
    let mut observed = vec![];
    loop {
        match stream.Next().await {
            Ok(Some(part)) => observed.extend(part),
            Err(Error::ResponseTooLarge { limit: 7, .. }) => break,
            other => panic!("unexpected stream result: {other:?}"),
        }
    }
    assert!(observed.len() <= 7);
    assert!(stream.IsClosed());
    assert!(stream.Next().await.is_err());
    timeout(Duration::from_secs(3), server)
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
async fn PerCallLimitsCannotWeakenClientBudgets() {
    let (base, server) = StartServer(vec![
        Reply::New(200, "12345678"),
        Reply::New(200, "123456789"),
    ])
    .await;
    let client = Client::New(
        Config::New("fixture-token")
            .unwrap()
            .WithBaseUrl(&base)
            .unwrap()
            .WithMaxResponseBytes(8)
            .unwrap(),
    )
    .unwrap();
    let narrow = RequestOptions::New().WithMaxResponseBytes(4).unwrap();
    let response = client
        .RequestRawWithOptions(Method::GET, "models", &[], None, &narrow)
        .await;
    assert!(matches!(
        response,
        Err(Error::ResponseTooLarge { limit: 4, .. })
    ));
    let wider = RequestOptions::New().WithMaxResponseBytes(100).unwrap();
    let response = client
        .RequestRawWithOptions(Method::GET, "models", &[], None, &wider)
        .await;
    assert!(matches!(
        response,
        Err(Error::ResponseTooLarge { limit: 8, .. })
    ));
    assert_eq!(Observations(server).await.len(), 2);

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let body = openai::MultipartBody::New()
        .WithText("purpose", "test")
        .unwrap();
    let narrow = RequestOptions::New().WithMaxUploadBytes(2).unwrap();
    let response: Result<Value, _> = LocalClient(&base)
        .RequestMultipartWithOptions(Method::POST, "files", &[], &body, &narrow)
        .await;
    assert!(matches!(response, Err(Error::InvalidRequest(_))));
    assert!(
        timeout(Duration::from_millis(30), listener.accept())
            .await
            .is_err()
    );

    let (base, server) = StartServer(vec![
        Reply::New(200, "data: 123456789\n\n").Header("Content-Type", "text/event-stream"),
    ])
    .await;
    let narrow = RequestOptions::New().WithMaxStreamEventBytes(6).unwrap();
    let mut stream = LocalClient(&base)
        .OpenWithOptions(Method::GET, "responses/id", &[], None, &narrow)
        .await
        .unwrap();
    assert!(matches!(stream.Next().await, Err(Error::StreamProtocol(_))));
    assert!(stream.IsClosed());
    Observations(server).await;

    let (base, server) = StartServer(vec![
        Reply::New(200, "123456789").Header("Content-Type", "application/octet-stream"),
    ])
    .await;
    let narrow = RequestOptions::New().WithMaxDownloadBytes(3).unwrap();
    assert!(matches!(
        LocalClient(&base)
            .OpenBinaryWithOptions(Method::GET, "files/id/content", &[], None, &narrow)
            .await,
        Err(Error::ResponseTooLarge { limit: 3, .. })
    ));
    Observations(server).await;
}

#[tokio::test]
async fn RetryAdviceExcessiveWaitKeepsOriginalApiStatusHeadersAndBody() {
    let body = r#"{"error":{"message":"Synthetic retry error","type":"synthetic_error","code":"synthetic_code"}}"#;
    for (status, hints) in [
        (429, vec![("Retry-After", "121")]),
        (503, vec![("Retry-After-Ms", "120001")]),
        (429, vec![("Retry-After-Ms", "1e999"), ("Retry-After", "2")]),
        (
            401,
            vec![("Retry-After", "1e999"), ("X-Should-Retry", "true")],
        ),
        (
            429,
            vec![("Retry-After-Ms", "120_001"), ("Retry-After", "2")],
        ),
        (503, vec![("Retry-After", "100")]),
        (429, vec![("Retry-After", "61")]),
        (429, vec![("Retry-After", "1"), ("X-Should-Retry", "false")]),
    ] {
        let mut reply = Reply::New(status, body).Header("X-Request-ID", "synthetic-id");
        for (key, value) in &hints {
            reply = reply.Header(key, value)
        }
        let (base, server) = StartServer(vec![reply]).await;
        let options = RequestOptions::New()
            .WithTimeout(Duration::from_secs(2))
            .unwrap();
        let error = LocalClient(&base)
            .RequestWithOptions::<Value>(Method::GET, "models/test", &[], None, &options)
            .await
            .unwrap_err();
        let Error::Api(api) = error else {
            panic!("Expected original API status")
        };
        assert_eq!(api.status.as_u16(), status);
        assert_eq!(api.requestId.as_deref(), Some("synthetic-id"));
        assert_eq!(api.Body(), body.as_bytes());
        assert_eq!(
            api.details.as_ref().unwrap().code.as_ref(),
            Some(&json!("synthetic_code"))
        );
        for (key, value) in hints {
            assert_eq!(api.Headers().get(key).unwrap().to_str().unwrap(), value)
        }
        assert!(!format!("{api:?}").contains("synthetic-id"));
        assert!(!format!("{api:?}").contains("Synthetic retry error"));
        let observed = Observations(server).await;
        assert_eq!(observed.len(), 1);
        assert_eq!(observed[0].requestLine, "GET /v1/models/test HTTP/1.1");
    }
}

#[tokio::test]
async fn PinnedClientRetryCapAndInvalidDatePreserveOriginalStatus() {
    for (status, hint) in [(429, "121"), (400, "Fri, 29 Sep 100000 16:26:57 GMT")] {
        let body = r#"{"error": {}}"#;
        let reply = Reply::New(status, body).Header("Retry-After", hint);
        let (base, server) = StartServer(vec![reply]).await;
        let result = LocalClient(&base)
            .RequestRaw(Method::GET, "foo", &[], None)
            .await;
        let Err(Error::Api(api)) = result else {
            panic!("Expected source API status failure")
        };
        assert_eq!(api.status.as_u16(), status);
        assert_eq!(api.Body(), body.as_bytes());
        assert_eq!(
            api.Headers().get("retry-after").unwrap().to_str().unwrap(),
            hint
        );
        assert_eq!(Observations(server).await.len(), 1);
    }
}

type RetryEvents = Arc<std::sync::Mutex<Vec<openai::RetryObservation::RetryEvent>>>;
type FinishedEvents = Arc<std::sync::Mutex<Vec<openai::RetryObservation::CallFinishedEvent>>>;
fn ObserverFixture() -> (
    openai::RetryObservation::CallObservers,
    RetryEvents,
    FinishedEvents,
) {
    use openai::RetryObservation::{CallObservers, RetryDecision};
    let retries = Arc::new(std::sync::Mutex::new(Vec::new()));
    let finished = Arc::new(std::sync::Mutex::new(Vec::new()));
    let next = retries.clone();
    let end = finished.clone();
    (
        CallObservers::New()
            .WithRetry(move |event| {
                next.lock().unwrap().push(event.clone());
                RetryDecision::Continue
            })
            .WithFinished(move |event| end.lock().unwrap().push(event.clone())),
        retries,
        finished,
    )
}

#[tokio::test]
async fn PinnedRetryEventsRawSummaryAndWireIdentity() {
    use openai::RetryObservation::{CallOutcome, RetryDelaySource, RetryReason, RetryStopReason};
    let (observers, retries, finished) = ObserverFixture();
    let (base, server) = StartServer(vec![
        Reply::New(429, r#"{"error":{"message":"synthetic private"}}"#)
            .Header("Retry-After-MS", "1")
            .Header("X-Request-ID", "first"),
        Reply::New(503, "{}")
            .Header("Retry-After", "0.001")
            .Header("X-Request-ID", "second"),
        Reply::New(200, r#"{"object":"list","data":[]}"#).Header("X-Request-ID", "last"),
    ])
    .await;
    let client = LocalClient(&base).WithCallObservers(observers);
    let raw = client
        .RequestRaw(Method::GET, "models", &[], None)
        .await
        .unwrap();
    let summary = raw.CallSummary().unwrap();
    let id = {
        let events = retries.lock().unwrap();
        let done = finished.lock().unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(done.as_slice(), std::slice::from_ref(summary));
        let first = &events[0];
        let second = &events[1];
        assert!(!first.callId.is_empty());
        assert_eq!(first.callId, second.callId);
        assert_eq!(first.callId, summary.callId);
        assert_eq!(
            (
                first.statusCode,
                first.requestId.as_deref(),
                first.attempt,
                first.nextAttempt,
                first.maxAttempts,
                first.reason,
                first.delaySource
            ),
            (
                Some(429),
                Some("first"),
                1,
                2,
                3,
                RetryReason::Http,
                RetryDelaySource::RetryAfterMs
            )
        );
        assert_eq!(
            (
                second.statusCode,
                second.requestId.as_deref(),
                second.attempt,
                second.nextAttempt,
                second.maxAttempts,
                second.reason,
                second.delaySource
            ),
            (
                Some(503),
                Some("second"),
                2,
                3,
                3,
                RetryReason::Http,
                RetryDelaySource::RetryAfter
            )
        );
        assert_eq!(first.serverDelay, Some(0.001));
        assert_eq!(first.plannedDelay, 0.001);
        assert_eq!(second.plannedDelay, 0.001);
        assert_eq!(
            (
                summary.outcome,
                summary.stopReason,
                summary.statusCode,
                summary.requestId.as_deref(),
                summary.attemptsSent,
                summary.retriesSent
            ),
            (
                CallOutcome::Success,
                RetryStopReason::Success,
                Some(200),
                Some("last"),
                3,
                2
            )
        );
        assert_eq!(raw.RetriesTaken(), 2);
        assert!(summary.totalWait > 0.0 && summary.totalWait <= summary.elapsed);
        let eventJson = serde_json::to_value(first).unwrap();
        assert_eq!(eventJson["call_id"], first.callId);
        assert_eq!(eventJson["delay_source"], "retry-after-ms");
        assert_eq!(eventJson["reason"], "http");
        let finishedJson = serde_json::to_value(summary).unwrap();
        assert_eq!(finishedJson["stop_reason"], "success");
        assert_eq!(finishedJson["attempts_sent"], 3);
        assert_eq!(
            raw.Parse::<Value>().unwrap(),
            json!({"object":"list","data":[]})
        );
        let id = first.callId.clone();
        assert!(!format!("{events:?}{done:?}").contains("fixture-token"));
        assert!(!format!("{events:?}{done:?}").contains("synthetic private"));
        id
    };
    let requests = Observations(server).await;
    assert_eq!(requests.len(), 3);
    assert!(
        requests
            .iter()
            .all(|r| !r.headers.values().any(|v| v.contains(&id)))
    );
}

#[tokio::test]
async fn PinnedNineNoRetryReasonsKeepOneDispatchAndNoWait() {
    use openai::RetryObservation::{CallOutcome, RetryStopReason::*};
    for (headers, budget, reason) in [
        (vec![("Retry-After", "121")], 2, RetryDelayExceeded),
        (
            vec![("X-Should-Retry", "true"), ("Retry-After", "121")],
            2,
            RetryDelayExceeded,
        ),
        (
            vec![("X-Should-Retry", "false"), ("Retry-After", "121")],
            2,
            NonRetryable,
        ),
        (
            vec![("X-Should-Retry", "false"), ("Retry-After-MS", "120001")],
            0,
            NonRetryable,
        ),
        (
            vec![("X-Should-Retry", "false"), ("Retry-After", "1e999")],
            2,
            NonRetryable,
        ),
        (vec![("X-Should-Retry", "false")], 2, NonRetryable),
        (vec![("X-Should-Retry", "false")], 0, NonRetryable),
        (vec![("X-Should-Retry", "true")], 0, RetriesExhausted),
        (vec![], 0, RetriesExhausted),
    ] {
        let (observers, retries, finished) = ObserverFixture();
        let mut reply = Reply::New(429, r#"{"error":{"code":"rate_limit_exceeded"}}"#)
            .Header("X-Request-ID", "first");
        for (name, value) in headers {
            reply = reply.Header(name, value);
        }
        let (base, server) = StartServer(vec![reply]).await;
        let client = LocalClient(&base).WithCallObservers(observers);
        let result = client
            .RequestRawWithOptions(
                Method::GET,
                "models",
                &[],
                None,
                &RequestOptions::New().WithMaxRetries(budget).unwrap(),
            )
            .await;
        match result {
            Err(openai::Error::Api(e)) => {
                assert_eq!(e.status.as_u16(), 429);
                assert_eq!(e.requestId.as_deref(), Some("first"));
                assert_eq!(e.Body(), br#"{"error":{"code":"rate_limit_exceeded"}}"#);
            }
            other => panic!("Expected original 429: {other:?}"),
        }
        assert!(retries.lock().unwrap().is_empty());
        {
            let finished = finished.lock().unwrap();
            assert_eq!(finished.len(), 1);
            let summary = &finished[0];
            assert_eq!(
                (
                    summary.outcome,
                    summary.stopReason,
                    summary.statusCode,
                    summary.attemptsSent,
                    summary.retriesSent,
                    summary.totalWait
                ),
                (CallOutcome::Error, reason, Some(429), 1, 0, 0.0)
            );
        }
        assert_eq!(Observations(server).await.len(), 1);
    }
}

#[tokio::test]
async fn ObservedTypedDecodeErrorAndOwnedStreamHandoffAreDistinct() {
    use openai::RetryObservation::{CallOutcome, RetryStopReason};
    let (observers, _, finished) = ObserverFixture();
    let (base, server) = StartServer(vec![
        Reply::New(200, "{").Header("X-Request-ID", "decode"),
        Reply::New(200, "data: not-json\r\n\r\n")
            .Header("Content-Type", "text/event-stream")
            .Header("X-Request-ID", "sse"),
        Reply::New(200, "synthetic bytes")
            .Header("Content-Type", "application/octet-stream")
            .Header("X-Request-ID", "open"),
    ])
    .await;
    let client = LocalClient(&base).WithCallObservers(observers);
    assert!(matches!(
        client
            .Request::<Value>(Method::GET, "models", &[], None)
            .await,
        Err(Error::Json { .. })
    ));
    {
        let done = finished.lock().unwrap();
        assert_eq!(done.len(), 1);
        assert_eq!(
            (
                done[0].outcome,
                done[0].stopReason,
                done[0].statusCode,
                done[0].requestId.as_deref()
            ),
            (
                CallOutcome::Error,
                RetryStopReason::Error,
                Some(200),
                Some("decode")
            )
        );
    }
    let mut stream = client.Open(Method::GET, "stream", &[], None).await.unwrap();
    {
        let done = finished.lock().unwrap();
        assert_eq!(done.len(), 2);
        assert_eq!(stream.CallSummary(), Some(&done[1]));
        assert_eq!(done[1].outcome, CallOutcome::Success);
        assert_eq!(done[1].requestId.as_deref(), Some("sse"));
    }
    assert!(stream.NextJson::<Value>().await.is_err());
    stream.Close();
    let mut opened = client
        .OpenRawWithOptions(Method::GET, "binary", &[], None, &RequestOptions::New())
        .await
        .unwrap();
    {
        let done = finished.lock().unwrap();
        assert_eq!(done.len(), 3);
        assert_eq!(opened.CallSummary(), Some(&done[2]));
        assert_eq!(done[2].outcome, CallOutcome::Success);
        assert_eq!(done[2].requestId.as_deref(), Some("open"));
    }
    let mut data = Vec::new();
    while let Some(chunk) = opened.Next().await.unwrap() {
        data.extend(chunk)
    }
    assert_eq!(data, b"synthetic bytes");
    assert!(opened.IsClosed());
    assert_eq!(finished.lock().unwrap().len(), 3);
    assert_eq!(Observations(server).await.len(), 3);
}

#[tokio::test]
async fn RetryObserverCanExplicitlyCancelBeforeAnyWaitOrReplay() {
    use openai::RetryObservation::{CallObservers, CallOutcome, RetryDecision, RetryStopReason};
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let done = events.clone();
    let observers = CallObservers::New()
        .WithRetry(|_| RetryDecision::Cancel)
        .WithFinished(move |e| done.lock().unwrap().push(e.clone()));
    let (base, server) = StartServer(vec![
        Reply::New(429, "{}")
            .Header("X-Request-ID", "limited")
            .Header("Retry-After", "1"),
    ])
    .await;
    let client = LocalClient(&base).WithCallObservers(observers);
    assert!(matches!(
        client.RequestRaw(Method::GET, "models", &[], None).await,
        Err(Error::Cancelled)
    ));
    {
        let events = events.lock().unwrap();
        assert_eq!(events.len(), 1);
        let e = &events[0];
        assert_eq!(
            (
                e.outcome,
                e.stopReason,
                e.statusCode,
                e.requestId.as_deref(),
                e.attemptsSent,
                e.retriesSent,
                e.totalWait
            ),
            (
                CallOutcome::Cancelled,
                RetryStopReason::Cancelled,
                Some(429),
                Some("limited"),
                1,
                0,
                0.0
            )
        );
    }
    assert_eq!(Observations(server).await.len(), 1);
}

#[tokio::test]
async fn DroppedFutureMeasuresPartialWaitAndDeliversOneCompletion() {
    use openai::RetryObservation::{CallObservers, CallOutcome, RetryDecision, RetryStopReason};
    let (wake, ready) = tokio::sync::oneshot::channel();
    let signal = std::sync::Mutex::new(Some(wake));
    let events = Arc::new(std::sync::Mutex::new(Vec::new()));
    let done = events.clone();
    let observers = CallObservers::New()
        .WithRetry(move |e| {
            assert_eq!(e.plannedDelay, 1.0);
            if let Some(signal) = signal.lock().unwrap().take() {
                let _ = signal.send(());
            }
            RetryDecision::Continue
        })
        .WithFinished(move |e| done.lock().unwrap().push(e.clone()));
    let (base, server) = StartServer(vec![
        Reply::New(429, "{}")
            .Header("X-Request-ID", "limited")
            .Header("Retry-After", "1"),
    ])
    .await;
    let client = LocalClient(&base).WithCallObservers(observers);
    let task =
        tokio::spawn(async move { client.RequestRaw(Method::GET, "models", &[], None).await });
    timeout(Duration::from_secs(2), ready)
        .await
        .unwrap()
        .unwrap();
    tokio::time::sleep(Duration::from_millis(30)).await;
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    {
        let events = events.lock().unwrap();
        assert_eq!(events.len(), 1);
        let e = &events[0];
        assert_eq!(
            (
                e.outcome,
                e.stopReason,
                e.statusCode,
                e.requestId.as_deref(),
                e.attemptsSent,
                e.retriesSent
            ),
            (
                CallOutcome::Cancelled,
                RetryStopReason::Cancelled,
                Some(429),
                Some("limited"),
                1,
                0
            )
        );
        assert!(e.totalWait > 0.0 && e.totalWait < 1.0);
    }
    assert_eq!(Observations(server).await.len(), 1);
}

#[tokio::test]
async fn ObserverCopiesAndCredentialFailureDoNotShareMutableCallIdentity() {
    use openai::RetryObservation::{CallOutcome, RetryStopReason};
    let (observers, retries, finished) = ObserverFixture();
    let (base, server) = StartServer(vec![
        Reply::New(200, "{}").Header("X-Request-ID", "first"),
        Reply::New(200, "{}").Header("X-Request-ID", "second"),
    ])
    .await;
    let client = LocalClient(&base).WithCallObservers(observers.clone());
    let noObserver = client.WithCallObservers(observers.WithoutRetry().WithoutFinished());
    let first = client
        .RequestRaw(Method::GET, "models", &[], None)
        .await
        .unwrap();
    let second = noObserver
        .RequestRaw(Method::GET, "models", &[], None)
        .await
        .unwrap();
    assert_ne!(
        first.CallSummary().unwrap().callId,
        second.CallSummary().unwrap().callId
    );
    assert_eq!(finished.lock().unwrap().len(), 1);
    assert!(retries.lock().unwrap().is_empty());
    assert_eq!(Observations(server).await.len(), 2);
    let (observers, _, finished) = ObserverFixture();
    let client = Client::New(
        Config::AdminOnly("synthetic-admin")
            .unwrap()
            .WithBaseUrl("http://127.0.0.1:1/v1")
            .unwrap()
            .WithCallObservers(observers),
    )
    .unwrap();
    assert!(matches!(
        client.RequestRaw(Method::GET, "models", &[], None).await,
        Err(Error::InvalidRequest(_))
    ));
    let done = finished.lock().unwrap();
    assert_eq!(done.len(), 1);
    let e = &done[0];
    assert_eq!(
        (
            e.outcome,
            e.stopReason,
            e.attemptsSent,
            e.retriesSent,
            e.statusCode,
            e.requestId.as_deref()
        ),
        (CallOutcome::Error, RetryStopReason::Error, 0, 0, None, None)
    );
}

#[tokio::test]
async fn GeneratedTypedAndEmbeddingCompatibilityErrorsFinalizeAfterProjection() {
    use openai::RetryObservation::{CallOutcome, RetryStopReason};
    let (observers, _, finished) = ObserverFixture();
    let (base,server)=StartServer(vec![
        Reply::New(200,"{}").Header("X-Request-ID","generated"),
        Reply::New(200,r#"{"data":[],"object":"list","model":"fixture","usage":{"prompt_tokens":1,"total_tokens":1}}"#).Header("X-Request-ID","embedding"),
    ]).await;
    let client = LocalClient(&base).WithCallObservers(observers);
    assert!(
        client
            .StrictStable()
            .Models()
            .Retrieve("fixture")
            .await
            .is_err()
    );
    let request = openai::Embeddings::EmbeddingCreateRequest::New("fixture", "text");
    assert!(client.Embeddings().Create(&request).await.is_err());
    {
        let done = finished.lock().unwrap();
        assert_eq!(done.len(), 2);
        for (entry, id) in done.iter().zip(["generated", "embedding"]) {
            assert_eq!(
                (
                    entry.outcome,
                    entry.stopReason,
                    entry.requestId.as_deref(),
                    entry.statusCode,
                    entry.attemptsSent
                ),
                (
                    CallOutcome::Error,
                    RetryStopReason::Error,
                    Some(id),
                    Some(200),
                    1
                )
            );
        }
    }
    assert_eq!(Observations(server).await.len(), 2);
}

#[tokio::test]
async fn RawAndOpenSummariesAreAvailableWithoutCallbacks() {
    use openai::RetryObservation::{CallOutcome, RetryStopReason};
    let (base, server) = StartServer(vec![
        Reply::New(429, "{}")
            .Header("Retry-After-MS", "1")
            .Header("X-Request-ID", "first"),
        Reply::New(200, r#"{"data":[],"object":"list"}"#).Header("X-Request-ID", "raw"),
        Reply::New(200, r#"{"data":[],"object":"list"}"#).Header("X-Request-ID", "open"),
    ])
    .await;
    let client = LocalClient(&base);
    let raw = client
        .RequestRaw(Method::GET, "models", &[], None)
        .await
        .unwrap();
    let summary = raw.CallSummary().unwrap();
    assert_eq!(
        (
            summary.outcome,
            summary.stopReason,
            summary.attemptsSent,
            summary.retriesSent,
            summary.requestId.as_deref()
        ),
        (
            CallOutcome::Success,
            RetryStopReason::Success,
            2,
            1,
            Some("raw")
        )
    );
    assert_eq!(raw.Parse::<Value>().unwrap()["data"], json!([]));
    let mut opened = client
        .OpenRawWithOptions(Method::GET, "models", &[], None, &RequestOptions::New())
        .await
        .unwrap();
    let openSummary = opened.CallSummary().unwrap().clone();
    assert_eq!(
        (
            openSummary.outcome,
            openSummary.attemptsSent,
            openSummary.retriesSent,
            openSummary.totalWait,
            openSummary.requestId.as_deref()
        ),
        (CallOutcome::Success, 1, 0, 0.0, Some("open"))
    );
    assert_eq!(opened.BytesRead(), 0);
    let mut bytes = Vec::new();
    while let Some(part) = opened.Next().await.unwrap() {
        bytes.extend(part)
    }
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap()["data"],
        json!([])
    );
    assert_eq!(opened.CallSummary(), Some(&openSummary));
    assert_eq!(Observations(server).await.len(), 3);
}

#[tokio::test]
async fn ConcurrentNativeCallSummariesKeepIndependentAttemptIdentity() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let slow = Arc::new(AtomicUsize::new(0));
    let count = slow.clone();
    let server = tokio::spawn(async move {
        let mut tasks = Vec::new();
        for _ in 0..3 {
            let (mut socket, _) = timeout(Duration::from_secs(5), listener.accept())
                .await
                .unwrap()
                .unwrap();
            let count = count.clone();
            tasks.push(tokio::spawn(async move{
        let request=ReadRequest(&mut socket).await;
        let (status,id,extra)=if request.requestLine.contains("/v1/slow "){if count.fetch_add(1,Ordering::SeqCst)==0{(429,"first","Retry-After-MS: 1\r\n")}else{(200,"slow","")}}else{assert!(request.requestLine.contains("/v1/fast "));(200,"fast","")};
        let head=format!("HTTP/1.1 {status} fixture\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: 2\r\nX-Request-ID: {id}\r\n{extra}\r\n");socket.write_all(head.as_bytes()).await.unwrap();let _=socket.write_all(b"{}").await;let _=socket.shutdown().await;
    }));
        }
        for task in tasks {
            task.await.unwrap();
        }
    });
    let (observers, retries, finished) = ObserverFixture();
    let client = LocalClient(&format!("http://{address}/v1")).WithCallObservers(observers);
    let (fast, delayed) = tokio::join!(
        client.RequestRaw(Method::GET, "fast", &[], None),
        client.RequestRaw(Method::GET, "slow", &[], None)
    );
    let fast = fast.unwrap();
    let delayed = delayed.unwrap();
    let fast = fast.CallSummary().unwrap();
    let delayed = delayed.CallSummary().unwrap();
    {
        let retry = retries.lock().unwrap();
        let done = finished.lock().unwrap();
        assert_eq!(retry.len(), 1);
        assert_eq!(done.len(), 2);
        assert_ne!(fast.callId, delayed.callId);
        assert_eq!(delayed.callId, retry[0].callId);
        assert_eq!(
            (
                fast.attemptsSent,
                fast.requestId.as_deref(),
                delayed.attemptsSent,
                delayed.requestId.as_deref()
            ),
            (1, Some("fast"), 2, Some("slow"))
        );
        assert!(done.contains(fast) && done.contains(delayed));
    }
    timeout(Duration::from_secs(6), server)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(slow.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn FailedSyntheticCredentialCallbackFinishesBeforeApiDispatch() {
    use openai::Providers::{
        ProviderAuthKind, ProviderConfig, ProviderCredential, ProviderTokenSource,
    };
    use openai::RetryObservation::{CallOutcome, RetryStopReason};
    let called = Arc::new(AtomicUsize::new(0));
    let copy = called.clone();
    let getter = ProviderTokenSource::New(move || {
        let copy = copy.clone();
        async move {
            copy.fetch_add(1, Ordering::SeqCst);
            Err::<String, Error>(Error::InvalidRequest(
                "synthetic fixture private failure".into(),
            ))
        }
    });
    let provider = ProviderConfig::Vertex(
        None,
        None,
        Some("http://127.0.0.1:1/v1"),
        ProviderCredential::Refreshable(ProviderAuthKind::Bearer, getter),
    )
    .unwrap();
    let (observers, retries, finished) = ObserverFixture();
    let client = Client::New(
        Config::ForProvider(provider)
            .unwrap()
            .WithCallObservers(observers),
    )
    .unwrap();
    assert!(matches!(
        client.RequestRaw(Method::GET, "models", &[], None).await,
        Err(Error::InvalidRequest(_))
    ));
    assert_eq!(called.load(Ordering::SeqCst), 1);
    assert!(retries.lock().unwrap().is_empty());
    let done = finished.lock().unwrap();
    assert_eq!(done.len(), 1);
    let event = &done[0];
    assert_eq!(
        (
            event.outcome,
            event.stopReason,
            event.statusCode,
            event.requestId.as_deref(),
            event.attemptsSent,
            event.retriesSent
        ),
        (CallOutcome::Error, RetryStopReason::Error, None, None, 0, 0)
    );
    assert!(!format!("{event:?}").contains("private failure"));
}

#[tokio::test]
async fn PinnedObserverCallbacksSerializeAndDecodeDuringActualCall() {
    use openai::RetryObservation::{
        CallFinishedEvent, CallObservers, RetryDecision, RetryEvent, RetryReason, RetryStopReason,
    };
    let records = Arc::new(std::sync::Mutex::new(Vec::<Vec<u8>>::new()));
    let retry = records.clone();
    let finished = records.clone();
    let callbacks = CallObservers::New()
        .WithRetry(move |event| {
            retry
                .lock()
                .unwrap()
                .push(serde_json::to_vec(event).unwrap());
            RetryDecision::Continue
        })
        .WithFinished(move |event| {
            finished
                .lock()
                .unwrap()
                .push(serde_json::to_vec(event).unwrap())
        });
    let (base, server) = StartServer(vec![
        Reply::New(429, "{}").Header("Retry-After-MS", "1"),
        Reply::New(200, "{}"),
    ])
    .await;
    let client = LocalClient(&base).WithCallObservers(callbacks);
    assert_eq!(
        client
            .Request::<Value>(Method::GET, "models", &[], None)
            .await
            .unwrap(),
        json!({})
    );
    assert_eq!(Observations(server).await.len(), 2);
    let records = records.lock().unwrap();
    assert_eq!(records.len(), 2);
    let retry: RetryEvent = serde_json::from_slice(&records[0]).unwrap();
    let finished: CallFinishedEvent = serde_json::from_slice(&records[1]).unwrap();
    assert_eq!(retry.reason, RetryReason::Http);
    assert_eq!(finished.stopReason, RetryStopReason::Success);
    assert_eq!(retry.callId, finished.callId);
}

#[tokio::test]
async fn PinnedFallibleObserverFailuresDoNotAffectRetryOrFinishedSequence() {
    use openai::RetryObservation::{
        CallFinishedEvent, CallObservers, CallOutcome, RetryDecision, RetryDelaySource, RetryEvent,
        RetryReason, RetryStopReason,
    };
    let trace: DispatchTrace = Arc::new(std::sync::Mutex::new(Vec::new()));
    let retryTrace = trace.clone();
    let finishedTrace = trace.clone();
    let retryEvents = Arc::new(std::sync::Mutex::new(Vec::<RetryEvent>::new()));
    let retryCopy = retryEvents.clone();
    let finalEvents = Arc::new(std::sync::Mutex::new(Vec::<CallFinishedEvent>::new()));
    let finalCopy = finalEvents.clone();
    let callbacks = CallObservers::New()
        .WithTryRetry(move |event| {
            retryTrace.lock().unwrap().push("retry");
            retryCopy.lock().unwrap().push(event.clone());
            Err::<RetryDecision, _>("synthetic observer failure")
        })
        .WithTryFinished(move |event| {
            finishedTrace.lock().unwrap().push("finished");
            finalCopy.lock().unwrap().push(event.clone());
            Err::<(), _>("synthetic observer failure")
        });
    let (base, server) = StartServerWithTrace(
        vec![
            Reply::New(429, "{}")
                .Header("X-Request-ID", "first")
                .Header("Retry-After-MS", "1")
                .Header("Retry-After", "10"),
            Reply::New(503, "{}")
                .Header("X-Request-ID", "second")
                .Header("Retry-After", "0.002"),
            Reply::New(200, r#"{"private":true}"#).Header("X-Request-ID", "last"),
        ],
        Some(trace.clone()),
    )
    .await;
    let client = LocalClient(&base).WithCallObservers(callbacks);
    let copied = client.clone();
    assert_eq!(
        copied
            .Request::<Value>(Method::GET, "models", &[], None)
            .await
            .unwrap(),
        json!({"private":true})
    );
    let requests = Observations(server).await;
    assert_eq!(requests.len(), 3);
    assert_eq!(
        *trace.lock().unwrap(),
        vec!["send", "retry", "send", "retry", "send", "finished"]
    );
    let retries = retryEvents.lock().unwrap();
    let done = finalEvents.lock().unwrap();
    assert_eq!(retries.len(), 2);
    assert_eq!(done.len(), 1);
    let (first, second, finalEvent) = (&retries[0], &retries[1], &done[0]);
    assert_eq!(first.callId, second.callId);
    assert_eq!(first.callId, finalEvent.callId);
    assert!(!first.callId.is_empty());
    assert!(requests.iter().all(|r| {
        !r.headers
            .values()
            .any(|value| value.contains(&first.callId))
    }));
    assert!(!format!("{retries:?}{done:?}").contains("private"));
    assert!(!format!("{retries:?}{done:?}").contains("fixture-token"));
    assert_eq!(
        (
            first.statusCode,
            first.requestId.as_deref(),
            first.reason,
            first.attempt,
            first.nextAttempt,
            first.maxAttempts
        ),
        (Some(429), Some("first"), RetryReason::Http, 1, 2, 3)
    );
    assert_eq!(
        (first.serverDelay, first.plannedDelay, first.delaySource),
        (Some(0.001), 0.001, RetryDelaySource::RetryAfterMs)
    );
    assert_eq!(
        (
            second.statusCode,
            second.requestId.as_deref(),
            second.attempt,
            second.nextAttempt
        ),
        (Some(503), Some("second"), 2, 3)
    );
    assert_eq!(
        (second.serverDelay, second.plannedDelay, second.delaySource),
        (Some(0.002), 0.002, RetryDelaySource::RetryAfter)
    );
    assert_eq!(
        (
            finalEvent.statusCode,
            finalEvent.requestId.as_deref(),
            finalEvent.outcome,
            finalEvent.stopReason,
            finalEvent.attemptsSent,
            finalEvent.retriesSent
        ),
        (
            Some(200),
            Some("last"),
            CallOutcome::Success,
            RetryStopReason::Success,
            3,
            2
        )
    );
    assert!(finalEvent.elapsed >= finalEvent.totalWait && finalEvent.totalWait > 0.0);
}

#[tokio::test]
async fn PinnedObserverCopiesInheritOverrideAndDisable() {
    use openai::RetryObservation::{CallFinishedEvent, CallObservers, RetryDecision, RetryEvent};
    let original = Arc::new(std::sync::Mutex::new(Vec::<CallFinishedEvent>::new()));
    let originalCopy = original.clone();
    let replacement = Arc::new(std::sync::Mutex::new(Vec::<CallFinishedEvent>::new()));
    let replacementCopy = replacement.clone();
    let retries = Arc::new(std::sync::Mutex::new(Vec::<RetryEvent>::new()));
    let retryCopy = retries.clone();
    let callbacks = CallObservers::New()
        .WithRetry(move |e| {
            retryCopy.lock().unwrap().push(e.clone());
            RetryDecision::Continue
        })
        .WithFinished(move |e| originalCopy.lock().unwrap().push(e.clone()));
    let (base, server) = StartServer(
        (0..8)
            .map(|_| Reply::New(429, "{}").Header("Retry-After-MS", "1"))
            .collect(),
    )
    .await;
    let parent = LocalClient(&base).WithCallObservers(callbacks.clone());
    let children = [
        parent.WithCallObservers(callbacks.clone().WithoutRetry()),
        parent.WithCallObservers(
            callbacks
                .clone()
                .WithFinished(move |e| replacementCopy.lock().unwrap().push(e.clone())),
        ),
        parent.WithCallObservers(callbacks.WithoutFinished()),
        parent,
    ];
    let options = RequestOptions::New().WithMaxRetries(1).unwrap();
    for child in children {
        assert!(
            matches!(child.RequestRawWithOptions(Method::GET,"models",&[],None,&options).await,Err(Error::Api(e)) if e.status.as_u16()==429)
        );
    }
    assert_eq!(Observations(server).await.len(), 8);
    let original = original.lock().unwrap();
    let replacement = replacement.lock().unwrap();
    let retries = retries.lock().unwrap();
    assert_eq!(
        (original.len(), replacement.len(), retries.len()),
        (2, 1, 3)
    );
    assert_eq!(retries[0].callId, replacement[0].callId);
    assert_eq!(retries[2].callId, original[1].callId);
    let ids = std::iter::once(original[0].callId.as_str())
        .chain(retries.iter().map(|e| e.callId.as_str()))
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), 4);
}

#[tokio::test]
async fn PinnedRawAndOpenSummaryWithAndWithoutFinished() {
    use openai::{
        Models::ModelPage,
        RetryObservation::{CallFinishedEvent, CallObservers, CallOutcome},
    };
    for withCallback in [false, true] {
        let finished = Arc::new(std::sync::Mutex::new(
            Vec::<(CallFinishedEvent, usize)>::new(),
        ));
        let copy = finished.clone();
        let callbacks = if withCallback {
            CallObservers::New().WithFinished(move |e| {
                copy.lock()
                    .unwrap()
                    .push((e.clone(), std::ptr::from_ref(e).addr()))
            })
        } else {
            CallObservers::New()
        };
        let (base, server) = StartServer(vec![
            Reply::New(429, "{}")
                .Header("Retry-After-MS", "1")
                .Header("X-Request-ID", "first"),
            Reply::New(200, r#"{"object":"list","data":[]}"#).Header("X-Request-ID", "last"),
            Reply::New(200, r#"{"data":[],"object":"list"}"#),
        ])
        .await;
        let client = LocalClient(&base).WithCallObservers(callbacks);
        let raw = client
            .RequestRaw(Method::GET, "models", &[], None)
            .await
            .unwrap();
        let summary = raw.CallSummary().unwrap();
        let rawAddr = std::ptr::from_ref(summary).addr();
        assert_eq!(
            (
                summary.outcome,
                summary.statusCode,
                summary.requestId.as_deref(),
                summary.attemptsSent,
                summary.retriesSent,
                raw.RetriesTaken()
            ),
            (CallOutcome::Success, Some(200), Some("last"), 2, 1, 1)
        );
        assert!(summary.totalWait > 0.0 && summary.totalWait <= summary.elapsed);
        assert!(raw.Parse::<ModelPage>().unwrap().data.is_empty());
        assert_eq!(
            std::ptr::from_ref(raw.CallSummary().unwrap()).addr(),
            rawAddr
        );
        {
            let done = finished.lock().unwrap();
            if withCallback {
                assert_eq!(done.len(), 1);
                assert_eq!(&done[0].0, summary);
                assert_eq!(done[0].1, rawAddr);
            } else {
                assert!(done.is_empty());
            }
        }
        let mut opened = client
            .OpenRawWithOptions(Method::GET, "models", &[], None, &RequestOptions::New())
            .await
            .unwrap();
        let openSummary = opened.CallSummary().unwrap().clone();
        let openAddr = std::ptr::from_ref(opened.CallSummary().unwrap()).addr();
        assert_eq!(
            (
                openSummary.outcome,
                openSummary.attemptsSent,
                openSummary.retriesSent,
                openSummary.totalWait
            ),
            (CallOutcome::Success, 1, 0, 0.0)
        );
        assert_eq!(opened.BytesRead(), 0);
        assert!(!opened.IsClosed());
        {
            let done = finished.lock().unwrap();
            if withCallback {
                assert_eq!(done.len(), 2);
                assert_eq!((&done[1].0, done[1].1), (&openSummary, openAddr));
            } else {
                assert!(done.is_empty());
            }
        }
        assert!(
            opened
                .ReadJson::<ModelPage>(4096)
                .await
                .unwrap()
                .data
                .is_empty()
        );
        assert!(opened.IsClosed());
        assert_eq!(
            std::ptr::from_ref(opened.CallSummary().unwrap()).addr(),
            openAddr
        );
        assert_eq!(
            finished.lock().unwrap().len(),
            if withCallback { 2 } else { 0 }
        );
        assert_eq!(Observations(server).await.len(), 3);
    }
}
