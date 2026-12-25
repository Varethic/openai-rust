use futures_util::{SinkExt, StreamExt};
use openai::Providers::{ProviderConfig, ProviderCredential};
use openai::Socket::{SocketMessage, SocketOptions, SocketTarget};
use openai::{Client, Config, Error};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tokio::{
    net::TcpListener,
    sync::oneshot,
    time::{Duration, timeout},
};
use tokio_tungstenite::{
    accept_async, accept_hdr_async,
    tungstenite::{
        Message,
        handshake::server::{Request, Response},
        protocol::{CloseFrame, frame::coding::CloseCode},
    },
};
type TestResult = Result<(), Box<dyn std::error::Error>>;
type Captured = (String, BTreeMap<String, String>);
fn Record(request: &Request) -> Captured {
    (
        request.uri().to_string(),
        request
            .headers()
            .iter()
            .filter_map(|(k, v)| {
                v.to_str()
                    .ok()
                    .map(|s| (k.as_str().to_owned(), s.to_owned()))
            })
            .collect(),
    )
}
async fn Fixture() -> Result<
    (
        String,
        oneshot::Receiver<Captured>,
        tokio::task::JoinHandle<Result<(), String>>,
    ),
    Box<dyn std::error::Error>,
> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let endpoint = format!("http://{}/v1", listener.local_addr()?);
    let (tx, rx) = oneshot::channel();
    let task = tokio::spawn(async move {
        let (socket, _) = timeout(Duration::from_secs(3), listener.accept())
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let mut stream = accept_hdr_async(socket, |req: &Request, mut res: Response| {
            let _ = tx.send(Record(req));
            res.headers_mut().insert(
                "x-request-id",
                "fixture-request".parse().expect("static header"),
            );
            Ok(res)
        })
        .await
        .map_err(|e| e.to_string())?;
        let message = timeout(Duration::from_secs(3), stream.next())
            .await
            .map_err(|e| e.to_string())?
            .ok_or("Missing native close")?
            .map_err(|e| e.to_string())?;
        if !matches!(message, Message::Close(_)) {
            return Err("Expected caller close frame".into());
        }
        Ok(())
    });
    Ok((endpoint, rx, task))
}
#[tokio::test]
async fn SocketRoutesExactNativeHandshakeAndClose() -> TestResult {
    for (target, path, beta) in [
        (SocketTarget::Responses, "/v1/responses", false),
        (SocketTarget::BetaResponses, "/v1/responses", false),
        (
            SocketTarget::Realtime {
                model: Some("m".into()),
                callId: Some("call-x".into()),
            },
            "/v1/realtime?model=m&call_id=call-x",
            false,
        ),
        (
            SocketTarget::BetaRealtime { model: "m".into() },
            "/v1/realtime?model=m",
            true,
        ),
        (
            SocketTarget::RealtimeTranslations { model: "m".into() },
            "/v1/realtime/translations?model=m",
            false,
        ),
        (SocketTarget::Live, "/v1/live/sessions", false),
        (
            SocketTarget::LiveSideband {
                sessionId: "session/1".into(),
                gracefulClose: Some(false),
            },
            "/v1/live/sessions/session%2F1/attach?graceful_close=false",
            false,
        ),
        (
            SocketTarget::LiveFork {
                sessionId: "session/1".into(),
            },
            "/v1/live/sessions/session%2F1/fork",
            false,
        ),
    ] {
        let (url, rx, server) = Fixture().await?;
        let client = Client::New(Config::New("synthetic-key")?.WithBaseUrl(&url)?)?;
        let stream = client
            .ConnectSocket(
                target,
                SocketOptions::New()
                    .WithHeader("X-Fixture-Header", "value")?
                    .WithTimeout(Duration::from_secs(3))?,
            )
            .await?;
        assert_eq!(stream.RequestId(), Some("fixture-request"));
        let (actual, headers) = rx.await?;
        assert_eq!(actual, path);
        assert_eq!(
            headers.get("authorization").map(String::as_str),
            Some("Bearer synthetic-key")
        );
        assert_eq!(
            headers.get("openai-beta").map(String::as_str),
            beta.then_some("realtime=v1")
        );
        assert_eq!(
            headers.get("x-fixture-header").map(String::as_str),
            Some("value")
        );
        stream.Close().await?;
        server.await??;
    }
    Ok(())
}
#[tokio::test]
async fn SocketActualJsonBinaryPongAndCloseOwnership() -> TestResult {
    let listener = TcpListener::bind(("127.0.0.1", 0)).await?;
    let url = format!("http://{}/v1", listener.local_addr()?);
    let server = tokio::spawn(async move {
        let (tcp, _) = timeout(Duration::from_secs(4), listener.accept())
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let mut ws = accept_async(tcp).await.map_err(|e| e.to_string())?;
        let message = ws
            .next()
            .await
            .ok_or("No client message")?
            .map_err(|e| e.to_string())?;
        if serde_json::from_str::<Value>(message.to_text().map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?
            != json!({"type":"response.create"})
        {
            return Err("Incorrect client JSON".into());
        }
        ws.send(Message::Ping(vec![7, 8].into()))
            .await
            .map_err(|e| e.to_string())?;
        ws.send(Message::Text(
            r#"{"type":"response.created","response":{"id":"fixture"}}"#.into(),
        ))
        .await
        .map_err(|e| e.to_string())?;
        let pong = timeout(Duration::from_secs(3), ws.next())
            .await
            .map_err(|e| e.to_string())?
            .ok_or("No pong")?
            .map_err(|e| e.to_string())?;
        if !matches!(pong,Message::Pong(bytes) if bytes.as_ref()==[7,8]) {
            return Err("Wrong pong".into());
        }
        ws.send(Message::Binary(vec![0, 255].into()))
            .await
            .map_err(|e| e.to_string())?;
        ws.send(Message::Close(Some(CloseFrame {
            code: CloseCode::Normal,
            reason: "fixture".into(),
        })))
        .await
        .map_err(|e| e.to_string())?;
        Ok::<(), String>(())
    });
    let client = Client::New(Config::New("dummy")?.WithBaseUrl(&url)?)?;
    let mut ws = client
        .ConnectSocket(
            SocketTarget::Responses,
            SocketOptions::New().WithTimeout(Duration::from_secs(4))?,
        )
        .await?;
    ws.SendJson(&json!({"type":"response.create"})).await?;
    let event: Value = ws.NextJson().await?.ok_or("No JSON event")?;
    assert_eq!(event["response"]["id"], "fixture");
    assert_eq!(ws.Next().await?, Some(SocketMessage::Binary(vec![0, 255])));
    assert_eq!(
        ws.Next().await?,
        Some(SocketMessage::Close {
            code: Some(1000),
            reason: "fixture".into()
        })
    );
    assert!(ws.IsClosed());
    assert!(ws.Next().await?.is_none());
    server.await??;
    Ok(())
}
#[tokio::test]
async fn NativeAzureRealtimeSocketUsesConfiguredDeploymentAndHeaderOnlyKey() -> TestResult {
    let (url, rx, server) = Fixture().await?;
    let config = Config::ForProvider(ProviderConfig::Azure(
        &url,
        "2024-02-01",
        Some("fixed"),
        ProviderCredential::AzureKey("fixture-key")?,
    )?)?;
    let client = Client::New(config)?;
    let ws = client
        .ConnectSocket(
            SocketTarget::Realtime {
                model: Some("other".into()),
                callId: None,
            },
            SocketOptions::New().WithTimeout(Duration::from_secs(3))?,
        )
        .await?;
    let (uri, headers) = rx.await?;
    let parsed = reqwest::Url::parse(&format!("http://localhost{uri}"))?;
    assert_eq!(parsed.path(), "/v1/openai/realtime");
    let q = parsed
        .query_pairs()
        .into_owned()
        .collect::<BTreeMap<_, _>>();
    assert_eq!(q.get("deployment").map(String::as_str), Some("fixed"));
    assert_eq!(q.get("api-version").map(String::as_str), Some("2024-02-01"));
    assert_eq!(q.len(), 2);
    assert!(!uri.contains("fixture-key"));
    assert_eq!(
        headers.get("api-key").map(String::as_str),
        Some("fixture-key")
    );
    assert!(!headers.contains_key("authorization"));
    ws.Close().await?;
    server.await??;
    Ok(())
}
#[tokio::test]
async fn SocketRefusesRedirectBeforeSendingCredentialToAnotherOrigin() -> TestResult {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let a = TcpListener::bind(("127.0.0.1", 0)).await?;
    let b = TcpListener::bind(("127.0.0.1", 0)).await?;
    let root = format!("http://{}/v1", a.local_addr()?);
    let location = format!("ws://{}/other", b.local_addr()?);
    let peer = tokio::spawn(async move {
        let (mut stream, _) = timeout(Duration::from_secs(3), a.accept())
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let mut header = vec![];
        while !header.ends_with(b"\r\n\r\n") {
            if header.len() > 16384 {
                return Err("Header limit".into());
            }
            let next = stream.read_u8().await.map_err(|e| e.to_string())?;
            header.push(next);
        }
        if !String::from_utf8_lossy(&header)
            .to_ascii_lowercase()
            .contains("authorization: bearer fixture")
        {
            return Err("No expected auth".into());
        }
        stream.write_all(format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").as_bytes()).await.map_err(|e|e.to_string())?;
        Ok::<(), String>(())
    });
    let client = Client::New(Config::New("fixture")?.WithBaseUrl(&root)?)?;
    let result = client
        .ConnectSocket(
            SocketTarget::Responses,
            SocketOptions::New().WithTimeout(Duration::from_secs(3))?,
        )
        .await;
    assert!(matches!(result,Err(Error::Api(ref e)) if e.status.as_u16()==302));
    peer.await??;
    assert!(
        timeout(Duration::from_millis(100), b.accept())
            .await
            .is_err()
    );
    Ok(())
}
#[test]
fn SocketOptionsReserveHandshakeAndAuthenticationFields() -> TestResult {
    for key in [
        "Authorization",
        "api-key",
        "Host",
        "Sec-WebSocket-Key",
        "Upgrade",
        "Cookie",
        "OpenAI-Beta",
    ] {
        assert!(SocketOptions::New().WithHeader(key, "fixture").is_err());
    }
    for key in ["token", "api-key", "model", "deployment", "api-version"] {
        assert!(SocketOptions::New().WithQuery(key, "fixture").is_err());
    }
    assert!(SocketOptions::New().WithMessageLimit(0).is_err());
    Ok(())
}
