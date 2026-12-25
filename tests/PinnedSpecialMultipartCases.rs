// Exact public pinned source literal special transport candidate.
#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{
    CheckAdvancedWire, CheckDecoded, Mock, PinnedWireEqual, Recorded, TestResult,
};
use openai::{Client, Config, Error, Files::FileData, Models::Optional, SpecialResources::*};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

#[derive(Deserialize)]
struct ExpectedPart {
    name: String,
    filename: Option<String>,
    mime: Option<String>,
    body: String,
}
enum ExpectedWire {
    Json(Value),
    Multipart(Vec<ExpectedPart>),
    Sdp(String),
    SdpSession { sdp: String, session: Value },
}
fn Head(record: &Recorded, path: &str, accept: &str) {
    assert_eq!(record.method, "POST");
    assert_eq!(record.target, path);
    assert_eq!(
        record.headers.get("accept").map(String::as_str),
        Some(accept)
    );
    assert_eq!(
        record.headers.get("authorization").map(String::as_str),
        Some("Bearer fixture")
    );
    assert_eq!(
        record.headers.get("x-stainless-lang").map(String::as_str),
        Some("rust")
    );
}
fn Parts(record: &Recorded) -> Result<Vec<(String, String)>, Box<dyn std::error::Error>> {
    let content = record
        .headers
        .get("content-type")
        .ok_or("Missing content type")?;
    let boundary = content
        .strip_prefix("multipart/form-data; boundary=")
        .ok_or("Missing multipart boundary")?;
    let text = std::str::from_utf8(&record.body)?;
    let marker = format!("--{}", boundary.trim_matches('"'));
    let mut parts = Vec::new();
    for part in text.split(&marker) {
        if part.is_empty() || part == "--\r\n" || part == "--" {
            continue;
        }
        let (headers, body) = part
            .strip_prefix("\r\n")
            .ok_or("Missing part prefix")?
            .split_once("\r\n\r\n")
            .ok_or("Missing part separator")?;
        parts.push((
            headers.to_owned(),
            body.strip_suffix("\r\n")
                .ok_or("Missing part trailer")?
                .to_owned(),
        ));
    }
    Ok(parts)
}
fn CheckPart(parts: &[(String, String)], expected: &ExpectedPart) {
    let marker = format!("name=\"{}\"", expected.name);
    assert!(
        parts.iter().any(|(header, body)| header.contains(&marker)
            && match &expected.filename {
                Some(f) => header.contains(&format!("filename=\"{f}\"")),
                None => !header.contains("filename="),
            }
            && expected.mime.as_ref().is_none_or(|m| header
                .to_ascii_lowercase()
                .contains(&format!("content-type: {}", m.to_ascii_lowercase())))
            && body == &expected.body),
        "Expected exact multipart field {}",
        expected.name
    );
}
fn CheckExpected(record: Recorded, path: &str, wire: &ExpectedWire) -> TestResult {
    match wire {
        ExpectedWire::Json(expected) => CheckAdvancedWire(
            record,
            "POST",
            path,
            vec![],
            expected.clone(),
            None,
            ("application/json", None),
        ),
        ExpectedWire::Multipart(expected) => {
            Head(&record, path, "application/json");
            let actual = Parts(&record)?;
            assert_eq!(actual.len(), expected.len());
            for part in expected {
                CheckPart(&actual, part);
            }
            Ok(())
        }
        ExpectedWire::Sdp(text) => {
            Head(&record, path, "application/sdp");
            assert_eq!(
                record.headers.get("content-type").map(String::as_str),
                Some("application/sdp")
            );
            assert_eq!(record.body, text.as_bytes());
            Ok(())
        }
        ExpectedWire::SdpSession { sdp, session } => {
            Head(&record, path, "application/sdp");
            let actual = Parts(&record)?;
            assert_eq!(actual.len(), 2);
            CheckPart(
                &actual,
                &ExpectedPart {
                    name: "sdp".into(),
                    filename: None,
                    mime: Some("application/sdp".into()),
                    body: sdp.clone(),
                },
            );
            let (headers, body) = actual
                .iter()
                .find(|(h, _)| h.contains("name=\"session\""))
                .ok_or("Missing session")?;
            assert!(!headers.contains("filename="));
            assert!(
                headers
                    .to_ascii_lowercase()
                    .contains("content-type: application/json")
            );
            assert!(PinnedWireEqual(
                &serde_json::from_str::<Value>(body)?,
                session
            ));
            Ok(())
        }
    }
}
async fn RawOpen<T: DeserializeOwned + Serialize>(
    plan: &UploadRequest<T>,
    response: &str,
    path: &str,
    wire: &ExpectedWire,
    config: Option<&Config>,
) -> TestResult {
    let expected: Value = serde_json::from_str(response)?;
    let mock = Mock::New(response)?;
    let client = match config {
        Some(config) => mock.ClientWith(config.clone())?,
        None => mock.Client()?,
    };
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    CheckDecoded(serde_json::to_value(raw.Parse::<T>()?)?, expected.clone())?;
    CheckExpected(mock.Finish()?, path, wire)?;
    let mock = Mock::New(response)?;
    let client = match config {
        Some(config) => mock.ClientWith(config.clone())?,
        None => mock.Client()?,
    };
    let mut opened = plan.OpenRaw(&client).await?;
    assert!(!opened.IsClosed());
    let mut bytes = Vec::new();
    while let Some(chunk) = opened.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(opened.IsClosed());
    CheckDecoded(
        serde_json::to_value(serde_json::from_slice::<T>(&bytes)?)?,
        expected,
    )?;
    CheckExpected(mock.Finish()?, path, wire)
}
async fn SdpModes(request: RealtimeCallCreateRequest, wire: ExpectedWire) -> TestResult {
    let answer = r#"{"foo":"bar"}"#;
    let mock = Mock::New(answer)?;
    let client = mock.Client()?;
    let resource = client.Realtime().Calls();
    let direct = resource.Create(&request).await?;
    assert_eq!(direct.Body(), answer.as_bytes());
    assert_eq!(direct.Parse::<Value>()?, json!({"foo":"bar"}));
    let plan = resource.PrepareCreate(&request)?;
    CheckExpected(mock.Finish()?, "/v1/realtime/calls", &wire)?;
    let mock = Mock::New(answer)?;
    let client = mock.Client()?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), answer.as_bytes());
    assert_eq!(raw.Parse::<Value>()?, json!({"foo":"bar"}));
    CheckExpected(mock.Finish()?, "/v1/realtime/calls", &wire)?;
    let mock = Mock::New(answer)?;
    let client = mock.Client()?;
    let mut opened = plan.OpenRaw(&client).await?;
    assert!(!opened.IsClosed());
    let mut bytes = Vec::new();
    while let Some(chunk) = opened.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, answer.as_bytes());
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes)?,
        json!({"foo":"bar"})
    );
    assert!(opened.IsClosed());
    CheckExpected(mock.Finish()?, "/v1/realtime/calls", &wire)
}

#[tokio::test]
async fn PinnedSpecialLiteral20FF106ADCD97D1E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let request = VideoCreateRequest {
        prompt: "x".into(),
        inputReference: Some(VideoInputReference::File(
            FileData::New("upload", b"Example data".to_vec())
                .WithMimeType("application/octet-stream"),
        )),
        model: Some("sora-2".into()),
        seconds: Some(VideoSeconds::Four),
        size: Some(VideoSize::Portrait),
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"model","body":"sora-2"},{"name":"prompt","body":"x"},{"name":"seconds","body":"4"},{"name":"size","body":"720x1280"},{"name":"input_reference","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"created_at":1,"id":"fixture","model":"sora-2","object":"video","progress":1,"seconds":"4","size":"720x1280","status":"queued"}"#;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Videos();
    let direct = resource.Create(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate(&request)?;
    CheckExpected(mock.Finish()?, "/v1/videos", &wire)?;
    assert_eq!(plan.OperationNotice(), Some(notice));
    RawOpen(&plan, response, "/v1/videos", &wire, Some(&config)).await?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSpecialLiteral306FC96E24C4A806() -> TestResult {
    SdpModes(RealtimeCallCreateRequest{sdp:"<SDP offer from RTCPeerConnection.createOffer()>".into(),session:Optional::Value(serde_json::from_str(r#"{"audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0,"type":"server_vad"}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto","type":"realtime"}"#)?)},ExpectedWire::SdpSession{sdp:"<SDP offer from RTCPeerConnection.createOffer()>".into(),session:serde_json::from_str(r#"{"audio":{"input":{"format":{"rate":24000,"type":"audio/pcm"},"noise_reduction":{"strength":0,"type":"near_field"},"transcription":{"delay":"minimal","keywords":["string"],"language":"language","languages":["en"],"model":"gpt-live-transcribe","prompt":"prompt"},"turn_detection":{"create_response":true,"idle_timeout_ms":5000,"interrupt_response":true,"prefix_padding_ms":0,"silence_duration_ms":0,"threshold":0,"type":"server_vad"}},"output":{"format":{"rate":24000,"type":"audio/pcm"},"speed":0.25,"voice":"alloy"}},"include":[],"instructions":"instructions","max_output_tokens":"inf","model":"gpt-realtime-2.1","output_modalities":["text"],"parallel_tool_calls":true,"prompt":{"id":"id","variables":{"foo":"string"},"version":"version"},"reasoning":{"effort":"minimal"},"tool_choice":"none","tools":[{"description":"description","name":"name","parameters":{},"type":"function"}],"tracing":"auto","truncation":"auto","type":"realtime"}"#)?}).await
}
#[tokio::test]
async fn PinnedSpecialLiteral4165AB54F0FC420F() -> TestResult {
    let request =
        FileData::New("upload", b"Example data".to_vec()).WithMimeType("application/octet-stream");
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"file","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"created_at":1,"object":"content_provenance_check","results":[{"type":"c2pa","outcome":"detected","validation_state":"trusted","issuer":"fixture"},{"type":"synthid","outcome":"not_detected"}]}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.ContentProvenanceChecks();
    let direct = resource.Create(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate(&request)?;
    CheckExpected(mock.Finish()?, "/v1/content_provenance_checks", &wire)?;
    RawOpen(
        &plan,
        response,
        "/v1/content_provenance_checks",
        &wire,
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedSpecialLiteral4835C070E325AB8B() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.edit")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let request = VideoEditRequest {
        prompt: "x".into(),
        video: VideoSource::File(
            FileData::New("upload", b"Example data".to_vec())
                .WithMimeType("application/octet-stream"),
        ),
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"prompt","body":"x"},{"name":"video","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"created_at":1,"id":"fixture","model":"sora-2","object":"video","progress":1,"seconds":"4","size":"720x1280","status":"queued"}"#;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Videos();
    let direct = resource.Edit(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareEdit(&request)?;
    CheckExpected(mock.Finish()?, "/v1/videos/edits", &wire)?;
    assert_eq!(plan.OperationNotice(), Some(notice));
    RawOpen(&plan, response, "/v1/videos/edits", &wire, Some(&config)).await?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSpecialLiteral4895CBA8619A63CB() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let request = SkillVersionCreateRequest::default();
    let resource = client.Skills().Versions();
    let diagnostic = "Expected a non-empty value for `skill_id` but received ''";
    assert!(
        matches!(resource.PrepareCreate("",&request),Err(Error::InvalidRequest(message)) if message==diagnostic)
    );
    assert!(
        matches!(resource.Create("",&request).await,Err(Error::InvalidRequest(message)) if message==diagnostic)
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSpecialLiteral55439B2481FB4EAC() -> TestResult {
    let request = ContainerFileCreateRequest {
        file: Some(
            FileData::New("upload", b"Example data".to_vec())
                .WithMimeType("application/octet-stream"),
        ),
        fileId: Some("file_id".into()),
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"file_id","body":"file_id"},{"name":"file","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"id":"fixture","bytes":12,"container_id":"container_id","created_at":1,"object":"container.file","path":"/fixture","source":"user"}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Containers().Files();
    let direct = resource.Create("container_id", &request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate("container_id", &request)?;
    CheckExpected(mock.Finish()?, "/v1/containers/container_id/files", &wire)?;
    RawOpen(
        &plan,
        response,
        "/v1/containers/container_id/files",
        &wire,
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedSpecialLiteral9AD141F99E43D4CC() -> TestResult {
    let request = SkillCreateRequest {
        files: Some(SkillFiles::Many(vec![
            FileData::New("upload", b"Example data".to_vec())
                .WithMimeType("application/octet-stream"),
        ])),
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"files[]","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"created_at":1,"default_version":"1","description":"fixture","id":"skill_123","latest_version":"1","name":"fixture","object":"skill"}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Skills();
    let direct = resource.Create(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate(&request)?;
    CheckExpected(mock.Finish()?, "/v1/skills", &wire)?;
    RawOpen(&plan, response, "/v1/skills", &wire, None).await
}
#[tokio::test]
async fn PinnedSpecialLiteralAF0A625F52860EE1() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.extend")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let request = VideoExtendRequest {
        prompt: "x".into(),
        seconds: VideoExtensionSeconds::Four,
        video: VideoSource::File(
            FileData::New("upload", b"Example data".to_vec())
                .WithMimeType("application/octet-stream"),
        ),
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"prompt","body":"x"},{"name":"seconds","body":"4"},{"name":"video","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"created_at":1,"id":"fixture","model":"sora-2","object":"video","progress":1,"seconds":"4","size":"720x1280","status":"queued"}"#;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Videos();
    let direct = resource.Extend(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareExtend(&request)?;
    CheckExpected(mock.Finish()?, "/v1/videos/extensions", &wire)?;
    assert_eq!(plan.OperationNotice(), Some(notice));
    RawOpen(
        &plan,
        response,
        "/v1/videos/extensions",
        &wire,
        Some(&config),
    )
    .await?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSpecialLiteralBC68DE9ED6FE4D3D() -> TestResult {
    let request = ContainerFileCreateRequest {
        file: None,
        fileId: None,
    };
    let wire = ExpectedWire::Json(serde_json::from_str(r#"{}"#)?);
    let response = r#"{"id":"fixture","bytes":12,"container_id":"container_id","created_at":1,"object":"container.file","path":"/fixture","source":"user"}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Containers().Files();
    let direct = resource.Create("container_id", &request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate("container_id", &request)?;
    CheckExpected(mock.Finish()?, "/v1/containers/container_id/files", &wire)?;
    RawOpen(
        &plan,
        response,
        "/v1/containers/container_id/files",
        &wire,
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedSpecialLiteralBD4C4669BAAE4186() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let request = ContainerFileCreateRequest::default();
    let resource = client.Containers().Files();
    let diagnostic = "Expected a non-empty value for `container_id` but received ''";
    assert!(
        matches!(resource.PrepareCreate("",&request),Err(Error::InvalidRequest(message)) if message==diagnostic)
    );
    assert!(
        matches!(resource.Create("",&request).await,Err(Error::InvalidRequest(message)) if message==diagnostic)
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSpecialLiteralC965472D5D2C6A5F() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.create_character")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let request = VideoCreateCharacterRequest {
        name: "x".into(),
        video: FileData::New("upload", b"Example data".to_vec())
            .WithMimeType("application/octet-stream"),
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"name","body":"x"},{"name":"video","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"created_at":1,"id":"fixture","name":"x"}"#;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Videos();
    let direct = resource.CreateCharacter(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreateCharacter(&request)?;
    CheckExpected(mock.Finish()?, "/v1/videos/characters", &wire)?;
    assert_eq!(plan.OperationNotice(), Some(notice));
    RawOpen(
        &plan,
        response,
        "/v1/videos/characters",
        &wire,
        Some(&config),
    )
    .await?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSpecialLiteralDDDB9BBEA241CD25() -> TestResult {
    let request = SkillCreateRequest { files: None };
    let wire = ExpectedWire::Json(serde_json::from_str(r#"{}"#)?);
    let response = r#"{"created_at":1,"default_version":"1","description":"fixture","id":"skill_123","latest_version":"1","name":"fixture","object":"skill"}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Skills();
    let direct = resource.Create(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate(&request)?;
    CheckExpected(mock.Finish()?, "/v1/skills", &wire)?;
    RawOpen(&plan, response, "/v1/skills", &wire, None).await
}
#[tokio::test]
async fn PinnedSpecialLiteralE5C190C6A997EF91() -> TestResult {
    let request = SkillVersionCreateRequest {
        default: Some(true),
        files: Some(SkillFiles::Many(vec![
            FileData::New("upload", b"Example data".to_vec())
                .WithMimeType("application/octet-stream"),
        ])),
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(
        r#"[{"name":"default","body":"true"},{"name":"files[]","filename":"upload","mime":"application/octet-stream","body":"Example data"}]"#,
    )?);
    let response = r#"{"created_at":1,"description":"fixture","id":"version_fixture","name":"fixture","object":"skill.version","skill_id":"skill_123","version":"1"}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Skills().Versions();
    let direct = resource.Create("skill_123", &request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate("skill_123", &request)?;
    CheckExpected(mock.Finish()?, "/v1/skills/skill_123/versions", &wire)?;
    RawOpen(
        &plan,
        response,
        "/v1/skills/skill_123/versions",
        &wire,
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedSpecialLiteralEC6E4D9CA93ABDD1() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let request = VideoCreateRequest {
        prompt: "x".into(),
        inputReference: None,
        model: None,
        seconds: None,
        size: None,
    };
    let wire = ExpectedWire::Multipart(serde_json::from_str(r#"[{"name":"prompt","body":"x"}]"#)?);
    let response = r#"{"created_at":1,"id":"fixture","model":"sora-2","object":"video","progress":1,"seconds":"4","size":"720x1280","status":"queued"}"#;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Videos();
    let direct = resource.Create(&request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate(&request)?;
    CheckExpected(mock.Finish()?, "/v1/videos", &wire)?;
    assert_eq!(plan.OperationNotice(), Some(notice));
    RawOpen(&plan, response, "/v1/videos", &wire, Some(&config)).await?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedSpecialLiteralEF3E640F761E28F3() -> TestResult {
    SdpModes(
        RealtimeCallCreateRequest {
            sdp: "<SDP offer from RTCPeerConnection.createOffer()>".into(),
            session: Optional::Missing,
        },
        ExpectedWire::Sdp("<SDP offer from RTCPeerConnection.createOffer()>".into()),
    )
    .await
}
#[tokio::test]
async fn PinnedSpecialLiteralFA75F1042D27C4EF() -> TestResult {
    let request = SkillVersionCreateRequest {
        default: None,
        files: None,
    };
    let wire = ExpectedWire::Json(serde_json::from_str(r#"{}"#)?);
    let response = r#"{"created_at":1,"description":"fixture","id":"version_fixture","name":"fixture","object":"skill.version","skill_id":"skill_123","version":"1"}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Skills().Versions();
    let direct = resource.Create("skill_123", &request).await?;
    CheckDecoded(
        serde_json::to_value(direct)?,
        serde_json::from_str(response)?,
    )?;
    let plan = resource.PrepareCreate("skill_123", &request)?;
    CheckExpected(mock.Finish()?, "/v1/skills/skill_123/versions", &wire)?;
    RawOpen(
        &plan,
        response,
        "/v1/skills/skill_123/versions",
        &wire,
        None,
    )
    .await
}
