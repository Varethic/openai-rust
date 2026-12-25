#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{ReadRequest, TestResult};
use base64::Engine;
use openai::Providers::{AwsCredentialSource, BedrockEndpoint, ProviderConfig, ProviderCredential};
use openai::SigV4::{AwsCredentials, SignAt, SigningDate, SigningRequest, SigningService};
use openai::{Client, Config, Error, MultipartBody, RequestOptions};
use reqwest::{
    Method, Url,
    header::{HeaderMap, HeaderName, HeaderValue},
};
use serde_json::{Value, json};
use std::{
    io::Write,
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::{Duration, Instant},
};
const ACCESS: &str = "AKIDEXAMPLE";
// Public AWS documentation example only, never used against a real endpoint.
const SECRET: &str = "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY";
#[test]
fn PinnedSharedAndTwoBedrockAuthCanonicalSigV4Vectors() -> TestResult {
    let shared: Value = serde_json::from_str(include_str!("fixtures/SharedSigV4.json"))?;
    assert_eq!(shared["service"], SigningService::BedrockMantle.Name());
    let credential = AwsCredentials::New(ACCESS, SECRET, Some("fixture-session-token"))?;
    let mut headers = HeaderMap::new();
    headers.insert("content-type", HeaderValue::from_static("application/json"));
    let request = &shared["request"];
    let url = Url::parse(request["url"].as_str().unwrap())?;
    let date = SigningDate::Parse("20250102T030405Z")?;
    let sign = SignAt(
        &credential,
        "us-east-1",
        SigningService::BedrockMantle,
        &date,
        SigningRequest {
            method: &Method::POST,
            url: &url,
            headers: &headers,
            body: request["body"].as_str().unwrap().as_bytes(),
        },
    )?;
    assert_eq!(
        sign.CanonicalRequestHash(),
        shared["expected"]["canonicalRequestHash"].as_str().unwrap()
    );
    assert_eq!(
        sign.PayloadHash(),
        shared["expected"]["payloadHash"].as_str().unwrap()
    );
    assert_eq!(
        sign.Headers()["authorization"].to_str()?,
        shared["expected"]["authorization"].as_str().unwrap()
    );
    assert_eq!(
        sign.Headers()["x-amz-date"].to_str()?,
        shared["expected"]["date"].as_str().unwrap()
    );
    let auth: Value = serde_json::from_str(include_str!("fixtures/BedrockAuthCases.json"))?;
    let mut n = 0;
    for item in auth["cases"].as_array().unwrap() {
        if item["kind"] != "sigv4" {
            continue;
        }
        n += 1;
        let given = &item["given"];
        assert_eq!(
            given["signing"]["service"],
            SigningService::BedrockMantle.Name()
        );
        assert_eq!(given["signing"]["region"], "us-east-1");
        assert_eq!(given["signing"]["timestamp"], "2026-06-01T12:34:56Z");
        assert_eq!(given["request"]["method"], "POST");
        let c = &given["credentials"];
        let credential = AwsCredentials::New(
            c["access_key_id"].as_str().unwrap(),
            c["secret_access_key"].as_str().unwrap(),
            c["session_token"].as_str(),
        )?;
        let mut headers = HeaderMap::new();
        let req = &given["request"];
        for (k, v) in req["headers"].as_object().unwrap() {
            headers.insert(
                HeaderName::from_bytes(k.as_bytes())?,
                HeaderValue::from_str(v.as_str().unwrap())?,
            );
        }
        let url = Url::parse(req["url"].as_str().unwrap())?;
        let body = base64::engine::general_purpose::STANDARD
            .decode(req["body_base64"].as_str().unwrap())?;
        let date = SigningDate::Parse("20260601T123456Z")?;
        let signed = SignAt(
            &credential,
            "us-east-1",
            SigningService::BedrockMantle,
            &date,
            SigningRequest {
                method: &Method::POST,
                url: &url,
                headers: &headers,
                body: &body,
            },
        )?;
        let expected = &item["expected"];
        assert_eq!(
            signed.CanonicalRequestHash(),
            expected["canonical_request_sha256"].as_str().unwrap()
        );
        assert_eq!(
            signed.PayloadHash(),
            expected["payload_sha256"].as_str().unwrap()
        );
        for (k, v) in expected["headers"].as_object().unwrap() {
            assert_eq!(
                signed.Headers().get(k).unwrap().to_str()?,
                v.as_str().unwrap()
            );
        }
        assert!(!format!("{credential:?} {signed:?}").contains(SECRET));
    }
    assert_eq!(n, 2);
    Ok(())
}
#[tokio::test]
async fn BedrockSigV4NativeRetryResolvesNewCredentialsAndSignsCapturedBody() -> TestResult {
    let server = TcpListener::bind(("127.0.0.1", 0))?;
    server.set_nonblocking(true)?;
    let base = format!("http://{}/openai/v1", server.local_addr()?);
    let worker = std::thread::spawn(move || -> Result<Vec<IndexedSupport::Recorded>, String> {
        let mut records = vec![];
        for (status, body) in [
            (
                "500 Internal Server Error",
                r#"{"error":{"message":"retry"}}"#,
            ),
            ("200 OK", "{}"),
        ] {
            let end = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match server.accept() {
                    Ok((s, _)) => break s,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end =>
                    {
                        std::thread::sleep(Duration::from_millis(2))
                    }
                    Err(e) => return Err(e.to_string()),
                }
            };
            records.push(ReadRequest(&mut stream)?);
            stream
                .set_write_timeout(Some(Duration::from_secs(3)))
                .map_err(|e| e.to_string())?;
            write!(stream,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nRetry-After: 0\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).map_err(|e|e.to_string())?;
        }
        Ok(records)
    });
    let count = Arc::new(AtomicUsize::new(0));
    let source = AwsCredentialSource::New({
        let count = Arc::clone(&count);
        move || {
            let count = Arc::clone(&count);
            async move {
                let id = if count.fetch_add(1, Ordering::SeqCst) == 0 {
                    "FIRSTACCESSKEY"
                } else {
                    "SECONDACCESSKEY"
                };
                AwsCredentials::New(id, SECRET, Some("fixture-session-token"))
            }
        }
    });
    let provider = ProviderConfig::Bedrock(
        BedrockEndpoint::Mantle,
        "us-east-1",
        Some(&base),
        ProviderCredential::RefreshableAws(source),
    )?;
    let client = Client::New(
        Config::ForProvider(provider)?
            .WithMaxRetries(1)?
            .WithTimeout(Duration::from_secs(5))?,
    )?;
    let body = json!({"input":"hello","model":"openai.gpt-oss-120b"});
    let options = RequestOptions::New().WithIdempotencyKey("fixture-repeat")?;
    let _: Value = client
        .RequestWithOptions(Method::POST, "responses", &[], Some(&body), &options)
        .await?;
    let records = worker.join().map_err(|_| "Worker panicked")??;
    assert_eq!(records.len(), 2);
    assert_eq!(count.load(Ordering::SeqCst), 2);
    for (record, access) in records.iter().zip(["FIRSTACCESSKEY", "SECONDACCESSKEY"]) {
        assert_eq!(record.method, "POST");
        assert_eq!(record.target, "/openai/v1/responses");
        assert_eq!(
            record.body,
            br#"{"input":"hello","model":"openai.gpt-oss-120b"}"#
        );
        let auth = record.headers.get("authorization").unwrap();
        assert!(auth.starts_with(&format!("AWS4-HMAC-SHA256 Credential={access}/")));
        let date = SigningDate::Parse(record.headers.get("x-amz-date").unwrap())?;
        let want = auth
            .split(", SignedHeaders=")
            .nth(1)
            .unwrap()
            .split(", Signature=")
            .next()
            .unwrap();
        let mut headers = HeaderMap::new();
        for name in want.split(';') {
            if ["x-amz-date", "x-amz-content-sha256", "x-amz-security-token"].contains(&name) {
                continue;
            }
            headers.insert(
                HeaderName::from_bytes(name.as_bytes())?,
                HeaderValue::from_str(
                    record
                        .headers
                        .get(name)
                        .ok_or("Missing signed wire header")?,
                )?,
            );
        }
        let uri = Url::parse(&format!(
            "http://{}{}",
            record.headers["host"], record.target
        ))?;
        let signed = SignAt(
            &AwsCredentials::New(access, SECRET, Some("fixture-session-token"))?,
            "us-east-1",
            SigningService::BedrockMantle,
            &date,
            SigningRequest {
                method: &Method::POST,
                url: &uri,
                headers: &headers,
                body: &record.body,
            },
        )?;
        assert_eq!(signed.Headers()["authorization"].to_str()?, auth);
        assert_eq!(
            record.headers["x-amz-content-sha256"],
            "9d161ca213ef31dd5b8f01f52294bcd5057bc778cf6ee7719e67b7ff43ef1022"
        );
    }
    Ok(())
}
#[tokio::test]
async fn SigV4NonReplayableMultipartFailsBeforeCredentialResolution() -> TestResult {
    let count = Arc::new(AtomicUsize::new(0));
    let source = AwsCredentialSource::New({
        let count = Arc::clone(&count);
        move || {
            let count = Arc::clone(&count);
            async move {
                count.fetch_add(1, Ordering::SeqCst);
                AwsCredentials::New(ACCESS, SECRET, None)
            }
        }
    });
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let base = format!("http://{}/v1", listener.local_addr()?);
    for retries in [0, 1] {
        let provider = ProviderConfig::Bedrock(
            BedrockEndpoint::Runtime,
            "us-east-1",
            Some(&base),
            ProviderCredential::RefreshableAws(source.clone()),
        )?;
        let client = Client::New(Config::ForProvider(provider)?.WithMaxRetries(retries)?)?;
        let multipart =
            MultipartBody::New().WithFile("file", "fixture.bin", None, b"bytes".to_vec())?;
        assert!(
            matches!(client.RequestMultipart::<Value>(Method::POST,"files",&[],&multipart).await,Err(Error::InvalidRequest(message)) if message.contains("replayable"))
        );
    }
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert!(matches!(listener.accept(),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock));
    Ok(())
}
