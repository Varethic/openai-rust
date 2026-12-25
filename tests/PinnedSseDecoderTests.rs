#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{ReadRequest, Recorded, TestResult};
use openai::{Client, Config};
use serde_json::{Value, json};
use std::{
    io::Write,
    net::TcpListener,
    thread,
    time::{Duration, Instant},
};

type Expected<'a> = (Option<&'a str>, &'a str, Option<Value>);

async fn Case(chunks: &[&[u8]], expected: Vec<Expected<'_>>) -> TestResult {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    let url = format!("http://{}/v1", listener.local_addr()?);
    listener.set_nonblocking(true)?;
    let chunks = chunks
        .iter()
        .map(|chunk| chunk.to_vec())
        .collect::<Vec<_>>();
    let server = thread::spawn(move || -> Result<Recorded, String> {
        let until = Instant::now() + Duration::from_secs(6);
        let mut stream = loop {
            match listener.accept() {
                Ok((s, _)) => break s,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < until => {
                    thread::sleep(Duration::from_millis(4))
                }
                Err(e) => return Err(e.to_string()),
            }
        };
        let record = ReadRequest(&mut stream)?;
        stream
            .set_write_timeout(Some(Duration::from_secs(3)))
            .map_err(|e| e.to_string())?;
        stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n").map_err(|e|e.to_string())?;
        // Actual HTTP chunk frames preserve each source literal boundary;
        // no use of line splitting which would split U+2028 or a UTF-8 fragment.
        for chunk in chunks {
            write!(stream, "{:X}\r\n", chunk.len()).map_err(|e| e.to_string())?;
            stream.write_all(&chunk).map_err(|e| e.to_string())?;
            stream.write_all(b"\r\n").map_err(|e| e.to_string())?;
            stream.flush().map_err(|e| e.to_string())?;
        }
        stream.write_all(b"0\r\n\r\n").map_err(|e| e.to_string())?;
        stream.flush().map_err(|e| e.to_string())?;
        Ok(record)
    });
    let client = Client::New(
        Config::New("synthetic")?
            .WithBaseUrl(&url)?
            .WithMaxRetries(0)?,
    )?;
    let mut events = client
        .Open(reqwest::Method::GET, "sse_fixture", &[], None)
        .await?;
    assert!(!events.IsClosed());
    for (eventType, data, parsed) in expected {
        let event = events.Next().await?.ok_or("missing SSE event")?;
        assert_eq!(event.eventType.as_deref(), eventType);
        assert_eq!(event.data, data);
        if let Some(expected) = parsed {
            assert_eq!(serde_json::from_str::<Value>(&event.data)?, expected);
        }
    }
    assert!(events.Next().await?.is_none());
    assert!(events.IsClosed());
    let record = server.join().map_err(|_| "SSE server panicked")??;
    assert_eq!(record.method, "GET");
    assert_eq!(record.target, "/v1/sse_fixture");
    assert_eq!(
        record.headers.get("authorization").map(String::as_str),
        Some("Bearer synthetic")
    );
    Ok(())
}

#[tokio::test]
async fn PinnedSseBasic() -> TestResult {
    Case(
        &[b"event: completion\n", b"data: {\"foo\":true}\n", b"\n"],
        vec![(
            Some("completion"),
            "{\"foo\":true}",
            Some(json!({"foo":true})),
        )],
    )
    .await
}
#[tokio::test]
async fn PinnedSseDataMissingEvent() -> TestResult {
    Case(
        &[b"data: {\"foo\":true}\n", b"\n"],
        vec![(None, "{\"foo\":true}", Some(json!({"foo":true})))],
    )
    .await
}
#[tokio::test]
async fn PinnedSseEventMissingData() -> TestResult {
    Case(&[b"event: ping\n", b"\n"], vec![(Some("ping"), "", None)]).await
}
#[tokio::test]
async fn PinnedSseMultipleEvents() -> TestResult {
    Case(
        &[b"event: ping\n", b"\n", b"event: completion\n", b"\n"],
        vec![(Some("ping"), "", None), (Some("completion"), "", None)],
    )
    .await
}
#[tokio::test]
async fn PinnedSseMultipleEventsWithData() -> TestResult {
    Case(
        &[
            b"event: ping\n",
            b"data: {\"foo\":true}\n",
            b"\n",
            b"event: completion\n",
            b"data: {\"bar\":false}\n",
            b"\n",
        ],
        vec![
            (Some("ping"), "{\"foo\":true}", Some(json!({"foo":true}))),
            (
                Some("completion"),
                "{\"bar\":false}",
                Some(json!({"bar":false})),
            ),
        ],
    )
    .await
}
#[tokio::test]
async fn PinnedSseMultipleDataLinesWithEmptyLine() -> TestResult {
    Case(
        &[
            b"event: ping\n",
            b"data: {\n",
            b"data: \"foo\":\n",
            b"data: \n",
            b"data:\n",
            b"data: true}\n",
            b"\n\n",
        ],
        vec![(
            Some("ping"),
            "{\n\"foo\":\n\n\ntrue}",
            Some(json!({"foo":true})),
        )],
    )
    .await
}
#[tokio::test]
async fn PinnedSseDataJsonEscapedDoubleNewLine() -> TestResult {
    Case(
        &[
            b"event: ping\n",
            b"data: {\"foo\": \"my long\\n\\ncontent\"}",
            b"\n\n",
        ],
        vec![(
            Some("ping"),
            "{\"foo\": \"my long\\n\\ncontent\"}",
            Some(json!({"foo":"my long\n\ncontent"})),
        )],
    )
    .await
}
#[tokio::test]
async fn PinnedSseMultipleDataLines() -> TestResult {
    Case(
        &[
            b"event: ping\n",
            b"data: {\n",
            b"data: \"foo\":\n",
            b"data: true}\n",
            b"\n\n",
        ],
        vec![(
            Some("ping"),
            "{\n\"foo\":\ntrue}",
            Some(json!({"foo":true})),
        )],
    )
    .await
}
#[tokio::test]
async fn PinnedSseSpecialNewLineCharacter() -> TestResult {
    Case(
        &[
            b"data: {\"content\":\" culpa\"}\n",
            b"\n",
            b"data: {\"content\":\" \xE2\x80\xA8\"}\n",
            b"\n",
            b"data: {\"content\":\"foo\"}\n",
            b"\n",
        ],
        vec![
            (
                None,
                "{\"content\":\" culpa\"}",
                Some(json!({"content":" culpa"})),
            ),
            (
                None,
                "{\"content\":\" \u{2028}\"}",
                Some(json!({"content":" \u{2028}"})),
            ),
            (
                None,
                "{\"content\":\"foo\"}",
                Some(json!({"content":"foo"})),
            ),
        ],
    )
    .await
}
#[tokio::test]
async fn PinnedSseMultiByteCharacterMultipleChunks() -> TestResult {
    let text = "\u{0438}\u{0437}\u{0432}\u{0435}\u{0441}\u{0442}\u{043D}\u{0438}";
    let raw = format!("{{\"content\":\"{text}\"}}");
    Case(
        &[
            b"data: {\"content\":\"",
            b"\xD0",
            b"\xB8\xD0\xB7\xD0",
            b"\xB2\xD0\xB5\xD1\x81\xD1\x82\xD0\xBD\xD0\xB8",
            b"\"}\n",
            b"\n",
        ],
        vec![(None, &raw, Some(json!({"content":text})))],
    )
    .await
}
