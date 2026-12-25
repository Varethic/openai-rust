#![allow(deprecated)]
#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::SpecialResources::VideoDownloadVariant;
use openai::{BinaryStream, Client, Config, Error, RawResponse};
use serde_json::{Value, json};
#[tokio::test]
async fn PinnedBinary01EA8DEA664B1135() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().Versions().Content().PrepareRetrieve("", "version"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Content().Retrieve("", "version").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Content().OpenRetrieve("", "version").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary0475CA29BDAF2289() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().PrepareContent("session_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `artifact_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().Content("session_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `artifact_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().OpenContent("session_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `artifact_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary11E60F9168C6F936() -> TestResult {
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Containers()
        .Files()
        .Content()
        .Retrieve("container_id", "file_id")
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Containers()
        .Files()
        .Content()
        .PrepareRetrieve("container_id", "file_id")?
        .SendRaw(&client)
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let mut stream: BinaryStream = client
        .Containers()
        .Files()
        .Content()
        .OpenRetrieve("container_id", "file_id")
        .await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers/container_id/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedBinary1CDFFB12A05A0A2C() -> TestResult {
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Live()
        .Sessions()
        .DownloadRecording("live_SQ")
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/live/sessions/live_SQ/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Live()
        .Sessions()
        .PrepareDownloadRecording("live_SQ")?
        .SendRaw(&client)
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/live/sessions/live_SQ/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let mut stream: BinaryStream = client
        .Live()
        .Sessions()
        .OpenDownloadRecording("live_SQ")
        .await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/live/sessions/live_SQ/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedBinary2D820498F9236E1E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().Content().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Content().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Content().OpenRetrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary5C2DFF18F28330C1() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.download_content")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config.clone())?;
    let raw: RawResponse = client
        .Videos()
        .DownloadContent("video_123", Some(VideoDownloadVariant::Video))
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123/content",
        serde_json::from_str(r#"[["variant","video"]]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config.clone())?;
    let raw: RawResponse = client
        .Videos()
        .PrepareDownloadContent("video_123", Some(VideoDownloadVariant::Video))?
        .SendRaw(&client)
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123/content",
        serde_json::from_str(r#"[["variant","video"]]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: BinaryStream = client
        .Videos()
        .OpenDownloadContent("video_123", Some(VideoDownloadVariant::Video))
        .await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123/content",
        serde_json::from_str(r#"[["variant","video"]]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary5F6431D3EA68FFC4() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().Files().Content().PrepareRetrieve("", "file_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Content().Retrieve("", "file_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Content().OpenRetrieve("", "file_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary687DD647C470146C() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.download_content")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config.clone())?;
    let raw: RawResponse = client.Videos().DownloadContent("video_123", None).await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config.clone())?;
    let raw: RawResponse = client
        .Videos()
        .PrepareDownloadContent("video_123", None)?
        .SendRaw(&client)
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: BinaryStream = client
        .Videos()
        .OpenDownloadContent("video_123", None)
        .await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary734D4A4C89D966F0() -> TestResult {
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client.Files().Content("file_id").await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client.Files().Content("file_id").await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let mut stream: BinaryStream = client.Files().OpenContent("file_id").await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedBinary83205433D7CF07F4() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().Files().Content().PrepareRetrieve("container_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Content().Retrieve("container_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Content().OpenRetrieve("container_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary83A154E67B62BF52() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Files().Content("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.Files().OpenContent("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary985204E4651C855A() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.download_content")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let client = Client::New(config.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Videos().PrepareDownloadContent("", None),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    assert!(
        matches!(client.Videos().DownloadContent("", None).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    assert!(
        matches!(client.Videos().OpenDownloadContent("", None).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinary9A1ED622E004751E() -> TestResult {
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Skills()
        .Versions()
        .Content()
        .Retrieve("skill_123", "version")
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions/version/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Skills()
        .Versions()
        .Content()
        .PrepareRetrieve("skill_123", "version")?
        .SendRaw(&client)
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions/version/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let mut stream: BinaryStream = client
        .Skills()
        .Versions()
        .Content()
        .OpenRetrieve("skill_123", "version")
        .await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/versions/version/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedBinaryA737D97734C1DF2B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().PrepareContent("", "artifact_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().Content("", "artifact_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().OpenContent("", "artifact_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinaryAE4A3B32C9A44B32() -> TestResult {
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client.Skills().Content().Retrieve("skill_123").await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Skills()
        .Content()
        .PrepareRetrieve("skill_123")?
        .SendRaw(&client)
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let mut stream: BinaryStream = client.Skills().Content().OpenRetrieve("skill_123").await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/skills/skill_123/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/binary", None),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedBinaryC05551E8198074B8() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().Versions().Content().PrepareRetrieve("skill_123", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `version` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Content().Retrieve("skill_123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `version` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Content().OpenRetrieve("skill_123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `version` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinaryC347FAA334E92BF5() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.files.retrieve_content")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The `.content()` method should be used instead"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let fixture = "fixture legacy content";
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config.clone())?;
    assert_eq!(client.Files().RetrieveContent("file_id").await?, fixture);
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/json", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config.clone())?;
    let raw: RawResponse = client.Files().RetrieveContentRaw("file_id").await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/json", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.ClientWith(config)?;
    let mut stream: BinaryStream = client.Files().OpenRetrieveContent("file_id").await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/files/file_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#"null"#)?,
        ("application/json", None),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinaryC47F93D9D8AB7271() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.files.retrieve_content")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The `.content()` method should be used instead"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let client = Client::New(config.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Files().RetrieveContent("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.Files().OpenRetrieveContent("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 2]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinaryCD4524CC5DD5A10B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Live().Sessions().PrepareDownloadRecording(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Live().Sessions().DownloadRecording("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Live().Sessions().OpenDownloadRecording("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedBinaryF2484D9164EA72FF() -> TestResult {
    let fixture = r#"{"foo":"bar"}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .Content("session_id", "artifact_id")
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts/artifact_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/octet-stream", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let raw: RawResponse = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .PrepareContent("session_id", "artifact_id")?
        .SendRaw(&client)
        .await?;
    assert_eq!(raw.Body(), fixture.as_bytes());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts/artifact_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/octet-stream", None),
    )?;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let mut stream: BinaryStream = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .OpenContent("session_id", "artifact_id")
        .await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, fixture.as_bytes());
    assert!(stream.IsClosed());
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts/artifact_id/content",
        serde_json::from_str(r#"[]"#)?,
        Value::Null,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/octet-stream", None),
    )?;
    Ok(())
}
