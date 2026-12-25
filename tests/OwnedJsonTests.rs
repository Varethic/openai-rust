#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::{Config, Error, RequestOptions};
use reqwest::Method;
use serde_json::{Value, json};

#[tokio::test]
async fn OwnedJsonParsingPreservesRequestIdAndClosesMalformedBody() -> TestResult {
    let mock = Mock::New(r#"{"truncated":"secret-fixture""#)?;
    let client = mock.Client()?;
    let mut stream = client
        .OpenRawWithOptions(
            Method::GET,
            "models/fixture",
            &[],
            None,
            &RequestOptions::default(),
        )
        .await?;
    assert!(!stream.IsClosed());
    let error = stream
        .ReadJson::<Value>(128)
        .await
        .expect_err("malformed JSON");
    assert!(matches!(&error,Error::Json {requestId:Some(id),..} if id=="fixture"));
    assert!(!error.to_string().contains("secret-fixture"));
    assert!(stream.IsClosed());
    assert!(matches!(
        stream.ReadJson::<Value>(128).await,
        Err(Error::InvalidRequest(_))
    ));
    assert_eq!(mock.Finish()?.target, "/v1/models/fixture");
    Ok(())
}

#[tokio::test]
async fn OwnedJsonRejectsPartialConsumptionWithoutDiscardingRemainingBytes() -> TestResult {
    let mock = Mock::New(r#"{"a":true}"#)?;
    let client = mock.Client()?;
    let mut stream = client
        .OpenRawWithOptions(
            Method::GET,
            "models/fixture",
            &[],
            None,
            &RequestOptions::default(),
        )
        .await?;
    let mut bytes = stream.Next().await?.expect("first bytes");
    assert!(!bytes.is_empty());
    assert!(matches!(
        stream.ReadJson::<Value>(128).await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(!stream.IsClosed());
    while let Some(chunk) = stream.Next().await? {
        bytes.extend_from_slice(&chunk);
    }
    assert!(stream.IsClosed());
    assert_eq!(serde_json::from_slice::<Value>(&bytes)?, json!({"a":true}));
    assert_eq!(mock.Finish()?.target, "/v1/models/fixture");
    Ok(())
}

#[tokio::test]
async fn OwnedJsonByteLimitIsBoundedIndependentlyOfDownloadLimit() -> TestResult {
    let mock = Mock::New(r#"{"a":true}"#)?;
    let client = mock.ClientWith(Config::New("fixture")?.WithMaxDownloadBytes(128)?)?;
    let mut stream = client
        .OpenRawWithOptions(
            Method::GET,
            "models/fixture",
            &[],
            None,
            &RequestOptions::default(),
        )
        .await?;
    for limit in [0, 128 * 1024 * 1024 + 1] {
        assert!(matches!(
            stream.ReadJson::<Value>(limit).await,
            Err(Error::InvalidRequest(_))
        ));
        assert!(!stream.IsClosed());
    }
    assert!(matches!(
        stream.ReadJson::<Value>(2).await,
        Err(Error::ResponseTooLarge { limit: 2, .. })
    ));
    assert!(stream.IsClosed());
    assert_eq!(stream.BytesRead(), 0);
    assert_eq!(mock.Finish()?.target, "/v1/models/fixture");
    Ok(())
}
