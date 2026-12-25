#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{ReadRequest, Recorded, TestResult};
use openai::{
    Chat::{ChatCompletionChunk, ChatCompletionCreateRequest},
    Client, Config, Error, TransportKind,
};
use std::{
    io::Write,
    net::{TcpListener, TcpStream},
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

const FIRST: &[u8] = b"data: {\"id\":\"synthetic\",\"object\":\"chat.completion.chunk\",\"created\":0,\"model\":\"synthetic\",\"choices\":[{\"index\":0,\"delta\":{\"content\":\"hello\"},\"finish_reason\":null}]}\n\n";

#[derive(Clone, Copy)]
enum Fault {
    Stall,
    Truncate,
}
struct FaultServer {
    url: String,
    stop: Sender<()>,
    worker: JoinHandle<Result<Vec<Recorded>, String>>,
}
fn Accept(listener: &TcpListener, until: Instant) -> Result<TcpStream, String> {
    loop {
        match listener.accept() {
            Ok((stream, _)) => return Ok(stream),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until => {
                thread::sleep(Duration::from_millis(4))
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}
fn TrackReplays(
    listener: &TcpListener,
    stop: Receiver<()>,
    records: &mut Vec<Recorded>,
) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(7);
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                records.push(ReadRequest(&mut stream)?);
                stream
                    .set_write_timeout(Some(Duration::from_secs(1)))
                    .map_err(|e| e.to_string())?;
                // If a regression retries after a delivered head, return an explicit error
                // so the test terminates rather than waiting for the client deadline.
                let _=stream.write_all(b"HTTP/1.1 500 Internal Server Error\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => (),
            Err(e) => return Err(e.to_string()),
        }
        if stop.try_recv().is_ok() || Instant::now() >= deadline {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(4));
    }
}
impl FaultServer {
    fn New(delivered: bool, fault: Fault) -> Result<Self, Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        listener.set_nonblocking(true)?;
        let url = format!("http://{}/v1", listener.local_addr()?);
        let (stop, signal) = mpsc::channel();
        let worker = thread::spawn(move || {
            let mut stream = Accept(&listener, Instant::now() + Duration::from_secs(8))?;
            let mut records = vec![ReadRequest(&mut stream)?];
            stream
                .set_write_timeout(Some(Duration::from_secs(2)))
                .map_err(|e| e.to_string())?;
            // Always deliver a complete successful HTTP head. A longer declared body
            // distinguishes a post-head timeout/truncation from ordinary EOF.
            write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nX-Request-ID: synthetic\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",FIRST.len()+64).map_err(|e|e.to_string())?;
            if delivered {
                stream.write_all(FIRST).map_err(|e| e.to_string())?;
            }
            stream.flush().map_err(|e| e.to_string())?;
            // Retain the accepted socket during a stall. Close it immediately in
            // the truncation branch, without satisfying the declared length.
            let _held = match fault {
                Fault::Stall => Some(stream),
                Fault::Truncate => {
                    drop(stream);
                    None
                }
            };
            TrackReplays(&listener, signal, &mut records)?;
            Ok(records)
        });
        Ok(Self { url, stop, worker })
    }
    fn Finish(self) -> Result<Vec<Recorded>, Box<dyn std::error::Error>> {
        let _ = self.stop.send(());
        self.worker
            .join()
            .map_err(|_| "fixture worker panicked")?
            .map_err(Into::into)
    }
}

async fn Case(delivered: bool, fault: Fault) -> TestResult {
    let server = FaultServer::New(delivered, fault)?;
    // Pinned Python source uses max_retries=2 and an injected timeout exception.
    // Native test uses an actual localhost response body deadline.
    let client = Client::New(
        Config::New("synthetic")?
            .WithBaseUrl(&server.url)?
            .WithTimeout(Duration::from_secs(2))?
            .WithMaxRetries(2)?,
    )?;
    let request = ChatCompletionCreateRequest::New("synthetic", vec![]);
    let mut stream = client.ChatCompletions().CreateStream(&request).await?;
    assert_eq!(stream.Status().as_u16(), 200);
    assert_eq!(stream.RequestId().as_deref(), Some("synthetic"));
    assert!(!stream.IsClosed());
    let mut received = Vec::new();
    let failure = loop {
        match stream.NextJson::<ChatCompletionChunk>().await {
            Ok(Some(chunk)) => {
                received.push(chunk.choices[0].delta.content.clone());
                assert!(received.len() <= 1, "unexpected duplicate event");
            }
            Ok(None) => {
                return Err("stream unexpectedly completed after incomplete HTTP body".into());
            }
            Err(error) => break error,
        }
    };
    match fault {
        Fault::Stall => assert!(
            matches!(failure, Error::Transport(TransportKind::Timeout)),
            "{failure:?}"
        ),
        Fault::Truncate => assert!(
            matches!(
                failure,
                Error::Transport(TransportKind::Body | TransportKind::Connection)
            ),
            "{failure:?}"
        ),
    }
    assert_eq!(
        received,
        if delivered {
            vec![Some("hello".into())]
        } else {
            vec![]
        }
    );
    assert!(stream.IsClosed());
    assert!(stream.NextJson::<ChatCompletionChunk>().await.is_err());
    assert!(!format!("{failure:?}").contains("Bearer synthetic"));
    assert!(!format!("{failure}").contains("Bearer synthetic"));
    let requests = server.Finish()?;
    assert_eq!(requests.len(), 1, "post-head body faults must never retry");
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].target, "/v1/chat/completions");
    assert_eq!(
        requests[0].headers.get("authorization").map(String::as_str),
        Some("Bearer synthetic")
    );
    let body: serde_json::Value = serde_json::from_slice(&requests[0].body)?;
    assert_eq!(
        body,
        serde_json::json!({"model":"synthetic","messages":[],"stream":true})
    );
    Ok(())
}

#[tokio::test]
async fn PinnedReadTimeoutBeforeFirstStreamEventNoRetry() -> TestResult {
    Case(false, Fault::Stall).await
}
#[tokio::test]
async fn PinnedReadTimeoutAfterOneStreamEventNoRetry() -> TestResult {
    Case(true, Fault::Stall).await
}
#[tokio::test]
async fn PinnedPrematureBodyBeforeFirstStreamEventNoRetry() -> TestResult {
    Case(false, Fault::Truncate).await
}
#[tokio::test]
async fn PinnedPrematureBodyAfterOneStreamEventNoRetry() -> TestResult {
    Case(true, Fault::Truncate).await
}
