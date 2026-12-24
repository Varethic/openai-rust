#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, ReadRequest, TestResult};
use openai::Providers::*;
use openai::{Client, Config, Error, MultipartBody, RequestOptions, TransportKind};
use reqwest::Method;
use serde_json::{Value, json};
use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

fn Azure(
    mock: &Mock,
    deployment: Option<&str>,
    credential: ProviderCredential,
) -> Result<Client, Error> {
    Client::New(
        Config::ForProvider(ProviderConfig::Azure(
            mock.BaseUrl(),
            "2024-02-01",
            deployment,
            credential,
        )?)?
        .WithMaxRetries(0)?,
    )
}
#[tokio::test]
async fn AzureAllEightDeploymentRoutesAndExplicitVersion() -> TestResult {
    for endpoint in [
        "completions",
        "chat/completions",
        "embeddings",
        "audio/transcriptions",
        "audio/translations",
        "audio/speech",
        "images/generations",
        "images/edits",
    ] {
        let mock = Mock::New("{}")?;
        let client = Azure(&mock, None, ProviderCredential::AzureKey("dummy-azure")?)?;
        let _: Value = client
            .Request(
                Method::POST,
                endpoint,
                &[("api-version", "2025-04-01-preview")],
                Some(&json!({"model":"deployment-1","input":"fixture"})),
            )
            .await?;
        let record = mock.Finish()?;
        assert_eq!(record.method, "POST");
        assert_eq!(
            record.target,
            format!(
                "/v1/openai/deployments/deployment-1/{endpoint}?api-version=2025-04-01-preview"
            )
        );
        assert_eq!(
            record.headers.get("api-key").map(String::as_str),
            Some("dummy-azure")
        );
        assert!(!record.headers.contains_key("authorization"));
        assert_eq!(
            serde_json::from_slice::<Value>(&record.body)?,
            json!({"model":"deployment-1","input":"fixture"})
        );
    }
    Ok(())
}
#[tokio::test]
async fn AzureFixedDeploymentAndNondeploymentSeparate() -> TestResult {
    for (path, expected) in [
        (
            "chat/completions",
            "/v1/openai/deployments/fixed/chat/completions?api-version=2024-02-01",
        ),
        ("responses", "/v1/openai/responses?api-version=2024-02-01"),
        ("models", "/v1/openai/models?api-version=2024-02-01"),
    ] {
        let mock = Mock::New("{}")?;
        let client = Azure(
            &mock,
            Some("fixed"),
            ProviderCredential::Bearer("dummy-token")?,
        )?;
        let _: Value = client
            .Request(Method::POST, path, &[], Some(&json!({"model":"other"})))
            .await?;
        let record = mock.Finish()?;
        assert_eq!(record.target, expected);
        assert_eq!(
            record.headers.get("authorization").map(String::as_str),
            Some("Bearer dummy-token")
        );
        assert!(!record.headers.contains_key("api-key"));
    }
    Ok(())
}
#[tokio::test]
async fn AzureMultipartUsesLogicalModelAndRetainsBytes() -> TestResult {
    let mock = Mock::New("{}")?;
    let client = Azure(&mock, None, ProviderCredential::AzureKey("dummy-azure")?)?;
    let form = MultipartBody::New()
        .WithText("model", "m-space 2")?
        .WithFile(
            "file",
            "fixture.bin",
            Some("application/octet-stream"),
            vec![1, 0, 255],
        )?;
    let _: Value = client
        .RequestMultipart(Method::POST, "audio/transcriptions", &[], &form)
        .await?;
    let record = mock.Finish()?;
    assert_eq!(
        record.target,
        "/v1/openai/deployments/m-space%202/audio/transcriptions?api-version=2024-02-01"
    );
    assert!(record.body.windows(3).any(|p| p == [1, 0, 255]));
    Ok(())
}
#[tokio::test]
async fn ProviderInvalidRoutingDoesNotResolveCredential() -> TestResult {
    let calls = Arc::new(AtomicUsize::new(0));
    let source = ProviderTokenSource::New({
        let calls = Arc::clone(&calls);
        move || {
            let calls = Arc::clone(&calls);
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok("dummy-never".into())
            }
        }
    });
    let config = Config::ForProvider(ProviderConfig::Azure(
        "http://127.0.0.1:0/",
        "2024-02-01",
        None,
        ProviderCredential::Refreshable(ProviderAuthKind::AzureApiKey, source),
    )?)?;
    assert!(config.clone().WithBaseUrl("https://other.invalid").is_err());
    assert!(config.clone().WithAdminKey("dummy-admin").is_err());
    for name in [
        "api-key",
        "authorization",
        "x-amz-date",
        "x-amz-security-token",
        "x-amz-content-sha256",
    ] {
        assert!(RequestOptions::default().WithHeader(name, "dummy").is_err());
    }
    let client = Client::New(config)?;
    for model in ["..", ".", "a\\b", "\u{0000}", ""] {
        assert!(matches!(
            client
                .Request::<Value>(
                    Method::POST,
                    "chat/completions",
                    &[],
                    Some(&json!({"model":model}))
                )
                .await,
            Err(Error::InvalidRequest(_))
        ));
    }
    let duplicate = MultipartBody::New()
        .WithText("model", "a")?
        .WithText("model", "b")?;
    assert!(matches!(
        client
            .RequestMultipart::<Value>(Method::POST, "images/edits", &[], &duplicate)
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(
        client
            .Request::<Value>(
                Method::GET,
                "models",
                &[("api-version", "a"), ("api-version", "b")],
                None
            )
            .await
            .is_err()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    Ok(())
}
#[test]
fn BedrockCanonicalDnsAndVertexRootsAreExact() -> TestResult {
    for (region, suffix) in [
        ("us-east-1", "amazonaws.com"),
        ("cn-north-1", "amazonaws.com.cn"),
        ("eusc-de-east-1", "amazonaws.eu"),
        ("us-iso-east-1", "c2s.ic.gov"),
        ("us-isob-east-1", "sc2s.sgov.gov"),
        ("eu-isoe-west-1", "cloud.adc-e.uk"),
        ("us-isof-south-1", "csp.hci.ic.gov"),
    ] {
        let config = ProviderConfig::Bedrock(
            BedrockEndpoint::Runtime,
            region,
            None,
            ProviderCredential::Bearer("dummy")?,
        )?;
        assert_eq!(
            config.BaseUrl().as_str(),
            format!("https://bedrock-runtime.{region}.{suffix}/openai/v1/")
        );
        assert_eq!(config.BedrockRegion(), Some(region));
    }
    let key = ProviderCredential::Bearer("dummy")?;
    assert!(
        ProviderConfig::Bedrock(
            BedrockEndpoint::Runtime,
            "us-east-1",
            Some("https://bedrock-mantle.us-east-1.api.aws/openai/v1"),
            key.clone()
        )
        .is_err()
    );
    assert!(
        ProviderConfig::Bedrock(
            BedrockEndpoint::Runtime,
            "us-east-1",
            Some("https://bedrock-runtime.us-west-2.amazonaws.com/openai/v1"),
            key.clone()
        )
        .is_err()
    );
    let mantle = ProviderConfig::Bedrock(BedrockEndpoint::Mantle, "us-east-1", None, key.clone())?;
    assert_eq!(
        mantle.BaseUrl().as_str(),
        "https://bedrock-mantle.us-east-1.api.aws/openai/v1/"
    );
    let normalized = ProviderConfig::Bedrock(
        BedrockEndpoint::Runtime,
        "us-east-1",
        Some("https://example.invalid/root/responses/resp_x"),
        key.clone(),
    )?;
    assert_eq!(
        normalized.BaseUrl().as_str(),
        "https://example.invalid/root/"
    );
    for (location, host) in [
        ("global", "aiplatform.googleapis.com"),
        ("us-central1", "us-central1-aiplatform.googleapis.com"),
    ] {
        let config = ProviderConfig::Vertex(
            Some("domain.example:project"),
            Some(location),
            None,
            key.clone(),
        )?;
        assert_eq!(
            config.BaseUrl().as_str(),
            format!(
                "https://{host}/v1/projects/domain.example:project/locations/{location}/publishers/openai/v1/"
            )
        );
        assert!(
            Config::ForProvider(config)?
                .WithOrganization("fixture")
                .is_err()
        );
    }
    Ok(())
}
#[tokio::test]
async fn BedrockAndVertexActualAuthAndTypedResponse() -> TestResult {
    for bedrock in [true, false] {
        let mock = Mock::New(r#"{"object":"list","data":[]}"#)?;
        let key = ProviderCredential::Bearer("dummy-provider")?;
        let provider = if bedrock {
            ProviderConfig::Bedrock(
                BedrockEndpoint::Mantle,
                "us-east-1",
                Some(mock.BaseUrl()),
                key,
            )?
        } else {
            ProviderConfig::Vertex(None, None, Some(mock.BaseUrl()), key)?
        };
        let client = Client::New(Config::ForProvider(provider)?.WithMaxRetries(0)?)?;
        let page = client.Models().List().await?;
        assert!(page.data.is_empty());
        let record = mock.Finish()?;
        assert_eq!(record.target, "/v1/models");
        assert_eq!(
            record.headers.get("authorization").map(String::as_str),
            Some("Bearer dummy-provider")
        );
    }
    Ok(())
}
#[tokio::test]
async fn CredentialRefreshUsesRemainingTimeoutAndRedaction() -> TestResult {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let base = format!("http://{}/v1", listener.local_addr()?);
    let worker = std::thread::spawn(move || -> Result<Vec<String>, String> {
        use std::io::Write;
        let mut values = Vec::new();
        for (status, body) in [
            (
                "429 Too Many Requests",
                r#"{"error":{"message":"temporary"}}"#,
            ),
            ("200 OK", "{}"),
        ] {
            let deadline = std::time::Instant::now() + Duration::from_secs(6);
            let mut socket = loop {
                match listener.accept() {
                    Ok((s, _)) => break s,
                    Err(e)
                        if e.kind() == std::io::ErrorKind::WouldBlock
                            && std::time::Instant::now() < deadline =>
                    {
                        std::thread::sleep(Duration::from_millis(2))
                    }
                    Err(e) => return Err(e.to_string()),
                }
            };
            let req = ReadRequest(&mut socket)?;
            values.push(
                req.headers
                    .get("authorization")
                    .cloned()
                    .ok_or("Missing authorization")?,
            );
            socket
                .set_write_timeout(Some(Duration::from_secs(5)))
                .map_err(|e| e.to_string())?;
            write!(socket,"HTTP/1.1 {status}\r\nContent-Type: application/json\r\nRetry-After: 0\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).map_err(|e|e.to_string())?;
        }
        Ok(values)
    });
    let calls = Arc::new(AtomicUsize::new(0));
    let source = ProviderTokenSource::New({
        let calls = Arc::clone(&calls);
        move || {
            let calls = Arc::clone(&calls);
            async move {
                let n = calls.fetch_add(1, Ordering::SeqCst);
                Ok(format!("dummy-{n}"))
            }
        }
    });
    let client = Client::New(
        Config::ForProvider(ProviderConfig::Vertex(
            None,
            None,
            Some(&base),
            ProviderCredential::Refreshable(ProviderAuthKind::Bearer, source),
        )?)?
        .WithMaxRetries(1)?
        .WithTimeout(Duration::from_secs(5))?,
    )?;
    let _: Value = client.Request(Method::GET, "models", &[], None).await?;
    assert_eq!(
        worker.join().map_err(|_| "Worker panic")??,
        ["Bearer dummy-0", "Bearer dummy-1"]
    );
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    let fails = ProviderTokenSource::New(|| async {
        Err(Error::InvalidRequest("secret-in-callback-error".into()))
    });
    let client = Client::New(Config::ForProvider(ProviderConfig::Vertex(
        None,
        None,
        Some("http://127.0.0.1:0"),
        ProviderCredential::Refreshable(ProviderAuthKind::Bearer, fails),
    )?)?)?;
    let error = client
        .Request::<Value>(Method::GET, "models", &[], None)
        .await
        .unwrap_err();
    assert!(!format!("{error:?} {error}").contains("secret-in-callback-error"));
    let slow = ProviderTokenSource::New(|| async {
        tokio::time::sleep(Duration::from_secs(1)).await;
        Ok("dummy".into())
    });
    let client = Client::New(
        Config::ForProvider(ProviderConfig::Vertex(
            None,
            None,
            Some("http://127.0.0.1:0"),
            ProviderCredential::Refreshable(ProviderAuthKind::Bearer, slow),
        )?)?
        .WithTimeout(Duration::from_millis(10))?,
    )?;
    assert!(matches!(
        client
            .Request::<Value>(Method::GET, "models", &[], None)
            .await,
        Err(Error::Transport(TransportKind::Timeout))
    ));
    Ok(())
}

#[tokio::test]
async fn PinnedAzureRewritePreservesModelAndNonDeploymentRoutes() -> TestResult {
    for deployment in [None, Some("fixed-deployment")] {
        for endpoint in ["chat/completions", "responses", "files"] {
            let mock = Mock::New("{}")?;
            let client = Azure(
                &mock,
                deployment,
                ProviderCredential::AzureKey("fixture-key")?,
            )?;
            let model = if deployment.is_some() || endpoint != "chat/completions" {
                ".."
            } else {
                "ordinary-model"
            };
            let _: Value = client
                .Request(Method::POST, endpoint, &[], Some(&json!({"model":model})))
                .await?;
            let prefix = if endpoint == "chat/completions" {
                format!("deployments/{}/", deployment.unwrap_or(model))
            } else {
                String::new()
            };
            let record = mock.Finish()?;
            assert_eq!(record.method, "POST");
            assert_eq!(
                record.target,
                format!("/v1/openai/{prefix}{endpoint}?api-version=2024-02-01")
            );
            assert_eq!(
                serde_json::from_slice::<Value>(&record.body)?,
                json!({"model":model})
            );
        }
    }
    Ok(())
}

#[tokio::test]
async fn PinnedAzureDotSegmentsAllEightEndpointsAndTypedChatDoNotSend() -> TestResult {
    use openai::Chat::ChatCompletionCreateRequest;
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let base = format!("http://{}", listener.local_addr()?);
    let count = Arc::new(AtomicUsize::new(0));
    let source = ProviderTokenSource::New({
        let count = Arc::clone(&count);
        move || {
            let count = Arc::clone(&count);
            async move {
                count.fetch_add(1, Ordering::SeqCst);
                Ok("dummy".into())
            }
        }
    });
    let client = Client::New(
        Config::ForProvider(ProviderConfig::Azure(
            &base,
            "2024-02-01",
            None,
            ProviderCredential::Refreshable(ProviderAuthKind::AzureApiKey, source),
        )?)?
        .WithTimeout(Duration::from_millis(40))?,
    )?;
    for model in [".", ".."] {
        for endpoint in [
            "completions",
            "chat/completions",
            "embeddings",
            "audio/transcriptions",
            "audio/translations",
            "audio/speech",
            "images/generations",
            "images/edits",
        ] {
            assert!(matches!(
                client
                    .Request::<Value>(Method::POST, endpoint, &[], Some(&json!({"model":model})))
                    .await,
                Err(Error::InvalidRequest(message)) if message.contains("dot-segment")
            ));
        }
        let request = ChatCompletionCreateRequest::New(model, vec![]);
        assert!(matches!(
            client.ChatCompletions().Create(&request).await,
            Err(Error::InvalidRequest(message)) if message.contains("dot-segment")
        ));
    }
    assert_eq!(count.load(Ordering::SeqCst), 0);
    assert!(matches!(listener.accept(),Err(error) if error.kind()==std::io::ErrorKind::WouldBlock));
    Ok(())
}

#[test]
fn PinnedProviderUnsafeRegionProjectEndpointAndEmptyTokenReject() -> TestResult {
    let key = ProviderCredential::Bearer("fixture")?;
    for region in [
        "us-east-1.amazonaws.com@attacker.example#",
        "us-east-1/../../attacker.example",
        "us-east-1?target=evil",
    ] {
        assert!(matches!(
            ProviderConfig::Bedrock(BedrockEndpoint::Runtime, region, None, key.clone()),
            Err(Error::InvalidRequest(message)) if message.contains("region is invalid")
        ));
    }
    for project in [".", ".."] {
        assert!(matches!(
            ProviderConfig::Vertex(Some(project), Some("global"), None, key.clone()),
            Err(Error::InvalidRequest(message)) if message.contains("project ID")
        ));
    }
    for base in [
        "http://aiplatform.googleapis.com/v1",
        "http://aiplatform.googleapis.com./v1",
        "http://googleapis.com/v1",
    ] {
        assert!(matches!(
            ProviderConfig::Vertex(None, None, Some(base), key.clone()),
            Err(Error::InvalidRequest(message)) if message.contains("HTTPS")
        ));
    }
    assert!(matches!(
        ProviderCredential::Bearer(""),
        Err(Error::InvalidRequest(message)) if message.contains("must not be empty")
    ));
    let provider = ProviderConfig::Bedrock(
        BedrockEndpoint::Mantle,
        "us-east-1",
        Some("https://example.com/openai/v1/responses"),
        key,
    )?;
    assert_eq!(
        provider.BaseUrl().as_str(),
        "https://example.com/openai/v1/"
    );
    Ok(())
}

#[tokio::test]
async fn PinnedAzureChatAllowsExplicitEmptyMessagesAndEncodesModel() -> TestResult {
    use openai::Chat::ChatCompletionCreateRequest;
    let mock = Mock::New(
        r#"{"id":"fixture","object":"chat.completion","created":1,"model":"fixture","choices":[]}"#,
    )?;
    let client = Azure(&mock, None, ProviderCredential::AzureKey("fixture")?)?;
    let result = client
        .ChatCompletions()
        .Create(&ChatCompletionCreateRequest::New("a/b %2e", vec![]))
        .await?;
    assert_eq!(result.id, "fixture");
    let record = mock.Finish()?;
    assert_eq!(
        record.target,
        "/v1/openai/deployments/a%2Fb%20%252e/chat/completions?api-version=2024-02-01"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&record.body)?,
        json!({"model":"a/b %2e","messages":[]})
    );
    Ok(())
}

#[tokio::test]
async fn PinnedAzureModelPathLiteralCasesThroughEveryDeploymentAndTypedChat() -> TestResult {
    use openai::Chat::ChatCompletionCreateRequest;
    let cases = [
        ("my-deployment_1.2", "my-deployment_1.2"),
        (".hidden", ".hidden"),
        ("...", "..."),
        ("a/b", "a%2Fb"),
        ("../other/operation#", "..%2Fother%2Foperation%23"),
        ("a/./b/../c", "a%2F.%2Fb%2F..%2Fc"),
        (
            "%2e%2E%2fother%3fquery%23fragment",
            "%252e%252E%252fother%253fquery%2523fragment",
        ),
        ("%252e%252e%252fother", "%25252e%25252e%25252fother"),
        ("%2e", "%252e"),
        (".%2E", ".%252E"),
        ("%2e.", "%252e."),
        ("a?api-version=other&x=y", "a%3Fapi-version%3Dother%26x%3Dy"),
        ("a#fragment", "a%23fragment"),
        ("a b", "a%20b"),
    ];
    for (model, encoded) in cases {
        for endpoint in [
            "completions",
            "chat/completions",
            "embeddings",
            "audio/transcriptions",
            "audio/translations",
            "audio/speech",
            "images/generations",
            "images/edits",
        ] {
            let mock = Mock::New("{}")?;
            let client = Azure(&mock, None, ProviderCredential::AzureKey("fixture")?)?;
            let _: Value = client
                .Request(Method::POST, endpoint, &[], Some(&json!({"model":model})))
                .await?;
            let record = mock.Finish()?;
            assert_eq!(record.method, "POST");
            assert_eq!(
                record.target,
                format!("/v1/openai/deployments/{encoded}/{endpoint}?api-version=2024-02-01")
            );
            assert_eq!(
                serde_json::from_slice::<Value>(&record.body)?,
                json!({"model":model})
            );
        }
        let mock = Mock::New(
            r#"{"id":"fixture","object":"chat.completion","created":1,"model":"fixture","choices":[]}"#,
        )?;
        let client = Azure(&mock, None, ProviderCredential::AzureKey("fixture")?)?;
        let _ = client
            .ChatCompletions()
            .Create(&ChatCompletionCreateRequest::New(model, vec![]))
            .await?;
        let record = mock.Finish()?;
        assert_eq!(
            record.target,
            format!("/v1/openai/deployments/{encoded}/chat/completions?api-version=2024-02-01")
        );
        assert_eq!(
            serde_json::from_slice::<Value>(&record.body)?,
            json!({"model":model,"messages":[]})
        );
    }
    // The Rust transport deliberately rejects controls and backslashes rather
    // than following the upstream path-template encoding for those two cases.
    let client = Client::New(Config::ForProvider(ProviderConfig::Azure(
        "http://127.0.0.1:0/",
        "2024-02-01",
        None,
        ProviderCredential::AzureKey("fixture")?,
    )?)?)?;
    for model in ["a\\b", "a\r\n/b"] {
        for endpoint in [
            "completions",
            "chat/completions",
            "embeddings",
            "audio/transcriptions",
            "audio/translations",
            "audio/speech",
            "images/generations",
            "images/edits",
        ] {
            assert!(matches!(
                client
                    .Request::<Value>(Method::POST, endpoint, &[], Some(&json!({"model":model})))
                    .await,
                Err(Error::InvalidRequest(_))
            ));
        }
    }
    Ok(())
}
