#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::Files::FileData;
use openai::Models::Optional;
use openai::SpecialResources::*;
use openai::{Client, Config, Error, RawResponse};
use serde_json::{Value, json};

const DATA: &str = "fixture\0data";
const SKILL: &str = r#"{"created_at":1,"default_version":"1","description":"fixture","id":"fixture","latest_version":"1","name":"fixture","object":"skill"}"#;
const VERSION: &str = r#"{"created_at":1,"description":"fixture","id":"fixture","name":"fixture","object":"skill.version","skill_id":"fixture","version":"1"}"#;
const VIDEO: &str = r#"{"created_at":1,"id":"fixture","model":"sora-2","object":"video","progress":1,"seconds":"4","size":"720x1280","status":"queued"}"#;
const CONTAINER: &str = r#"{"id":"fixture","bytes":7,"container_id":"c","created_at":1,"object":"container.file","path":"/fixture","source":"user"}"#;

fn File() -> FileData {
    FileData::New("fixture.bin", b"fixture".to_vec()).WithMimeType("application/octet-stream")
}
fn CheckBinary(
    mock: Mock,
    raw: RawResponse,
    path: &str,
    query: Vec<(String, String)>,
    accept: &str,
    beta: Option<String>,
) -> TestResult {
    assert_eq!(raw.Body(), DATA.as_bytes());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        path,
        query,
        Value::Null,
        beta,
        (accept, None),
    )
}
async fn CheckOpen(
    plan: BinaryRequest,
    path: &str,
    query: Vec<(String, String)>,
    accept: &'static str,
    beta: Option<String>,
) -> TestResult {
    let mock = Mock::Reply(DATA, accept)?;
    let client = mock.Client()?;
    let mut stream = plan.OpenRaw(&client).await?;
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, DATA.as_bytes());
    assert!(stream.IsClosed());
    CheckAdvancedWire(
        mock.Finish()?,
        "GET",
        path,
        query,
        Value::Null,
        beta,
        (accept, None),
    )
}

#[tokio::test]
async fn PinnedArtifactContentBinaryAndOwnedStream() -> TestResult {
    let mock = Mock::Reply(DATA, "application/octet-stream")?;
    let client = mock.Client()?;
    let resource = client.Beta().Agents().Sessions().Artifacts();
    let raw = resource.Content("s/id", "a+id").await?;
    let path = "/v1/agents/sessions/s%2Fid/artifacts/a%2Bid/content";
    CheckBinary(
        mock,
        raw,
        path,
        vec![],
        "application/octet-stream",
        Some("agents=v1".into()),
    )?;
    CheckOpen(
        resource.PrepareContent("s/id", "a+id")?,
        path,
        vec![],
        "application/octet-stream",
        Some("agents=v1".into()),
    )
    .await
}
#[tokio::test]
async fn PinnedSessionEventStreamQueryHeaderAndClose() -> TestResult {
    let mock = Mock::Sse("data: {\"type\":\"session.created\"}\n\ndata: [DONE]\n\n")?;
    let client = mock.Client()?;
    let params = AgentSessionEventStreamRequest {
        includeObfuscation: Some(false),
    };
    let mut stream = client
        .Beta()
        .Agents()
        .Sessions()
        .Events()
        .Stream("s/id", &params)
        .await?;
    assert_eq!(
        stream.NextJson::<Value>().await?.ok_or("Missing event")?["type"],
        "session.created"
    );
    assert!(stream.NextJson::<Value>().await?.is_none());
    assert!(stream.IsClosed());
    CheckEventWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/s%2Fid/events",
        vec![("include_obfuscation".into(), "false".into())],
        Value::Null,
        Some("agents=v1".into()),
    )
}
#[tokio::test]
async fn PinnedContainerFileContentBinaryAndOpen() -> TestResult {
    let mock = Mock::Reply(DATA, "application/binary")?;
    let client = mock.Client()?;
    let resource = client.Containers().Files().Content();
    let path = "/v1/containers/c%2Fid/files/f%2Bid/content";
    CheckBinary(
        mock,
        resource.Retrieve("c/id", "f+id").await?,
        path,
        vec![],
        "application/binary",
        None,
    )?;
    CheckOpen(
        resource.PrepareRetrieve("c/id", "f+id")?,
        path,
        vec![],
        "application/binary",
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedLiveRecordingBinaryAndOpen() -> TestResult {
    let mock = Mock::Reply(DATA, "application/binary")?;
    let client = mock.Client()?;
    let resource = client.Live().Sessions();
    let path = "/v1/live/sessions/s%2Fid/content";
    CheckBinary(
        mock,
        resource.DownloadRecording("s/id").await?,
        path,
        vec![],
        "application/binary",
        None,
    )?;
    CheckOpen(
        resource.PrepareDownloadRecording("s/id")?,
        path,
        vec![],
        "application/binary",
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedSkillContentBinaryAndOpen() -> TestResult {
    let mock = Mock::Reply(DATA, "application/binary")?;
    let client = mock.Client()?;
    let resource = client.Skills().Content();
    let path = "/v1/skills/s%2Fid/content";
    CheckBinary(
        mock,
        resource.Retrieve("s/id").await?,
        path,
        vec![],
        "application/binary",
        None,
    )?;
    CheckOpen(
        resource.PrepareRetrieve("s/id")?,
        path,
        vec![],
        "application/binary",
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedSkillVersionContentBinaryAndOpen() -> TestResult {
    let mock = Mock::Reply(DATA, "application/binary")?;
    let client = mock.Client()?;
    let resource = client.Skills().Versions().Content();
    let path = "/v1/skills/s%2Fid/versions/1%2B2/content";
    CheckBinary(
        mock,
        resource.Retrieve("s/id", "1+2").await?,
        path,
        vec![],
        "application/binary",
        None,
    )?;
    CheckOpen(
        resource.PrepareRetrieve("s/id", "1+2")?,
        path,
        vec![],
        "application/binary",
        None,
    )
    .await
}
#[tokio::test]
async fn PinnedVideoContentVariantBinaryAndOpen() -> TestResult {
    let mock = Mock::Reply(DATA, "application/binary")?;
    let client = mock.Client()?;
    let resource = client.Videos();
    let path = "/v1/videos/v%2Fid/content";
    let v = Some(VideoDownloadVariant::Thumbnail);
    let q = vec![("variant".into(), "thumbnail".into())];
    CheckBinary(
        mock,
        resource.DownloadContent("v/id", v).await?,
        path,
        q.clone(),
        "application/binary",
        None,
    )?;
    CheckOpen(
        resource.PrepareDownloadContent("v/id", v)?,
        path,
        q,
        "application/binary",
        None,
    )
    .await
}

fn Head(record: &Recorded, path: &str, accept: &str) -> TestResult {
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
    Ok(())
}
type Parts = Vec<(String, String)>;
fn Form(record: Recorded, path: &str, accept: &str) -> Result<Parts, Box<dyn std::error::Error>> {
    Head(&record, path, accept)?;
    let content = record
        .headers
        .get("content-type")
        .ok_or("Missing content type")?;
    let boundary = content
        .strip_prefix("multipart/form-data; boundary=")
        .ok_or("Expected multipart boundary")?;
    let raw = String::from_utf8(record.body)?;
    let marker = format!("--{}", boundary.trim_matches('"'));
    let mut parts = vec![];
    for item in raw.split(&marker) {
        if item.is_empty() || item == "--\r\n" || item == "--" {
            continue;
        }
        let item = item.strip_prefix("\r\n").ok_or("Part prefix")?;
        let (header, body) = item.split_once("\r\n\r\n").ok_or("Part separator")?;
        parts.push((
            header.to_owned(),
            body.strip_suffix("\r\n").ok_or("Part trailer")?.to_owned(),
        ));
    }
    Ok(parts)
}
fn Part(
    parts: &Parts,
    name: &str,
    filename: Option<&str>,
    mime: Option<&str>,
    body: &str,
) -> TestResult {
    let marker = format!("name=\"{name}\"");
    assert!(
        parts.iter().any(|(header, value)| header.contains(&marker)
            && filename
                .is_none_or(|filename| header.contains(&format!("filename=\"{filename}\"")))
            && mime.is_none_or(|mime| header
                .to_ascii_lowercase()
                .contains(&format!("content-type: {mime}")))
            && value == body),
        "Missing expected synthetic multipart field {name}"
    );
    Ok(())
}
async fn CheckUploadOpen<T>(plan: &UploadRequest<T>, response: &str, path: &str) -> TestResult {
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = body.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    Head(&mock.Finish()?, path, "application/json")
}

#[tokio::test]
async fn PinnedContainerFileCreateConditionalJsonMultipartAndOpen() -> TestResult {
    let mock = Mock::New(CONTAINER)?;
    let client = mock.Client()?;
    let p = ContainerFileCreateRequest {
        file: None,
        fileId: Some("f/id".into()),
    };
    assert_eq!(
        client.Containers().Files().Create("c/id", &p).await?.id,
        "fixture"
    );
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/containers/c%2Fid/files",
        vec![],
        json!({"file_id":"f/id"}),
        None,
    )?;
    let mock = Mock::New(CONTAINER)?;
    let client = mock.Client()?;
    let p = ContainerFileCreateRequest {
        file: Some(File()),
        fileId: Some("existing".into()),
    };
    let resource = client.Containers().Files();
    assert_eq!(resource.Create("c/id", &p).await?.bytes, 7);
    let parts = Form(
        mock.Finish()?,
        "/v1/containers/c%2Fid/files",
        "application/json",
    )?;
    Part(
        &parts,
        "file",
        Some("fixture.bin"),
        Some("application/octet-stream"),
        "fixture",
    )?;
    Part(&parts, "file_id", None, None, "existing")?;
    CheckUploadOpen(
        &resource.PrepareCreate("c/id", &p)?,
        CONTAINER,
        "/v1/containers/c%2Fid/files",
    )
    .await
}
#[tokio::test]
async fn PinnedProvenanceMultipartAndTaggedResponse() -> TestResult {
    let response = r#"{"created_at":1,"object":"content_provenance_check","results":[{"type":"c2pa","outcome":"detected","validation_state":"trusted","issuer":"fixture"},{"type":"synthid","outcome":"not_detected"}]}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.ContentProvenanceChecks();
    let file = File();
    let actual = resource.Create(&file).await?;
    assert!(matches!(actual.results[0], ProvenanceResult::C2pa { .. }));
    assert!(matches!(
        actual.results[1],
        ProvenanceResult::SynthId { .. }
    ));
    Part(
        &Form(
            mock.Finish()?,
            "/v1/content_provenance_checks",
            "application/json",
        )?,
        "file",
        Some("fixture.bin"),
        Some("application/octet-stream"),
        "fixture",
    )?;
    assert!(serde_json::from_value::<ContentProvenanceCheck>(json!({"created_at":1,"object":"content_provenance_check","results":[{"type":"unrecognized","outcome":"detected"}]})).is_err());
    CheckUploadOpen(
        &resource.PrepareCreate(&file)?,
        response,
        "/v1/content_provenance_checks",
    )
    .await
}
#[tokio::test]
async fn PinnedSkillCreateSingleRepeatedAndOmitted() -> TestResult {
    let mock = Mock::New(SKILL)?;
    let client = mock.Client()?;
    let p = SkillCreateRequest::default();
    assert_eq!(client.Skills().Create(&p).await?.id, "fixture");
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/skills",
        vec![],
        json!({}),
        None,
    )?;
    let mock = Mock::New(SKILL)?;
    let client = mock.Client()?;
    let p = SkillCreateRequest {
        files: Some(SkillFiles::Single(File())),
    };
    client.Skills().Create(&p).await?;
    Part(
        &Form(mock.Finish()?, "/v1/skills", "application/json")?,
        "files",
        Some("fixture.bin"),
        Some("application/octet-stream"),
        "fixture",
    )?;
    let mock = Mock::New(SKILL)?;
    let client = mock.Client()?;
    let p = SkillCreateRequest {
        files: Some(SkillFiles::Many(vec![
            File(),
            FileData::New("second.zip", b"second".to_vec()),
        ])),
    };
    let resource = client.Skills();
    resource.Create(&p).await?;
    let parts = Form(mock.Finish()?, "/v1/skills", "application/json")?;
    Part(&parts, "files[]", Some("fixture.bin"), None, "fixture")?;
    Part(&parts, "files[]", Some("second.zip"), None, "second")?;
    CheckUploadOpen(&resource.PrepareCreate(&p)?, SKILL, "/v1/skills").await
}
#[tokio::test]
async fn PinnedSkillVersionConditionalDefaultAndFileArray() -> TestResult {
    let mock = Mock::New(VERSION)?;
    let client = mock.Client()?;
    let p = SkillVersionCreateRequest {
        default: Some(false),
        files: None,
    };
    client.Skills().Versions().Create("s/id", &p).await?;
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/skills/s%2Fid/versions",
        vec![],
        json!({"default":false}),
        None,
    )?;
    let mock = Mock::New(VERSION)?;
    let client = mock.Client()?;
    let p = SkillVersionCreateRequest {
        default: Some(false),
        files: Some(SkillFiles::Many(vec![File()])),
    };
    let resource = client.Skills().Versions();
    assert_eq!(resource.Create("s/id", &p).await?.skillId, "fixture");
    let parts = Form(
        mock.Finish()?,
        "/v1/skills/s%2Fid/versions",
        "application/json",
    )?;
    Part(&parts, "default", None, None, "false")?;
    Part(&parts, "files[]", Some("fixture.bin"), None, "fixture")?;
    CheckUploadOpen(
        &resource.PrepareCreate("s/id", &p)?,
        VERSION,
        "/v1/skills/s%2Fid/versions",
    )
    .await
}
#[tokio::test]
async fn PinnedVideoCreateMultipartFileAndReferenceVariants() -> TestResult {
    let mut p = VideoCreateRequest {
        prompt: "fixture".into(),
        inputReference: None,
        model: Some("sora-2".into()),
        seconds: Some(VideoSeconds::Four),
        size: Some(VideoSize::Portrait),
    };
    let mock = Mock::New(VIDEO)?;
    let client = mock.Client()?;
    assert_eq!(client.Videos().Create(&p).await?.id, "fixture");
    let parts = Form(mock.Finish()?, "/v1/videos", "application/json")?;
    Part(&parts, "prompt", None, None, "fixture")?;
    Part(&parts, "seconds", None, None, "4")?;
    Part(&parts, "size", None, None, "720x1280")?;
    p.inputReference = Some(VideoInputReference::File(File()));
    let mock = Mock::New(VIDEO)?;
    let client = mock.Client()?;
    let resource = client.Videos();
    resource.Create(&p).await?;
    Part(
        &Form(mock.Finish()?, "/v1/videos", "application/json")?,
        "input_reference",
        Some("fixture.bin"),
        None,
        "fixture",
    )?;
    CheckUploadOpen(&resource.PrepareCreate(&p)?, VIDEO, "/v1/videos").await?;
    p.inputReference = Some(VideoInputReference::Image(ImageInputReferenceParam {
        fileId: Some("fixture-id".into()),
        imageUrl: None,
    }));
    let mock = Mock::New(VIDEO)?;
    let client = mock.Client()?;
    client.Videos().Create(&p).await?;
    Part(
        &Form(mock.Finish()?, "/v1/videos", "application/json")?,
        "input_reference[file_id]",
        None,
        None,
        "fixture-id",
    )
}
#[tokio::test]
async fn PinnedVideoCharacterMultipartFileAndResult() -> TestResult {
    let response = r#"{"id":"fixture","created_at":1,"name":"fixture"}"#;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let p = VideoCreateCharacterRequest {
        name: "fixture".into(),
        video: File(),
    };
    let resource = client.Videos();
    assert_eq!(
        resource.CreateCharacter(&p).await?.id.as_deref(),
        Some("fixture")
    );
    let parts = Form(mock.Finish()?, "/v1/videos/characters", "application/json")?;
    Part(&parts, "name", None, None, "fixture")?;
    Part(&parts, "video", Some("fixture.bin"), None, "fixture")?;
    CheckUploadOpen(
        &resource.PrepareCreateCharacter(&p)?,
        response,
        "/v1/videos/characters",
    )
    .await
}
#[tokio::test]
async fn PinnedVideoEditMultipartFileAndReference() -> TestResult {
    let mock = Mock::New(VIDEO)?;
    let client = mock.Client()?;
    let resource = client.Videos();
    let p = VideoEditRequest {
        prompt: "fixture".into(),
        video: VideoSource::File(File()),
    };
    resource.Edit(&p).await?;
    Part(
        &Form(mock.Finish()?, "/v1/videos/edits", "application/json")?,
        "video",
        Some("fixture.bin"),
        None,
        "fixture",
    )?;
    CheckUploadOpen(&resource.PrepareEdit(&p)?, VIDEO, "/v1/videos/edits").await?;
    let mock = Mock::New(VIDEO)?;
    let client = mock.Client()?;
    let p = VideoEditRequest {
        prompt: "fixture".into(),
        video: VideoSource::Reference {
            id: "video-id".into(),
        },
    };
    client.Videos().Edit(&p).await?;
    Part(
        &Form(mock.Finish()?, "/v1/videos/edits", "application/json")?,
        "video[id]",
        None,
        None,
        "video-id",
    )
}
#[tokio::test]
async fn PinnedVideoExtendMultipartFileAndReference() -> TestResult {
    let mock = Mock::New(VIDEO)?;
    let client = mock.Client()?;
    let resource = client.Videos();
    let p = VideoExtendRequest {
        prompt: "fixture".into(),
        seconds: VideoExtensionSeconds::Eight,
        video: VideoSource::File(File()),
    };
    resource.Extend(&p).await?;
    let parts = Form(mock.Finish()?, "/v1/videos/extensions", "application/json")?;
    Part(&parts, "seconds", None, None, "8")?;
    Part(&parts, "video", Some("fixture.bin"), None, "fixture")?;
    CheckUploadOpen(&resource.PrepareExtend(&p)?, VIDEO, "/v1/videos/extensions").await?;
    let mock = Mock::New(VIDEO)?;
    let client = mock.Client()?;
    let p = VideoExtendRequest {
        prompt: "fixture".into(),
        seconds: VideoExtensionSeconds::Sixteen,
        video: VideoSource::Reference {
            id: "video-id".into(),
        },
    };
    client.Videos().Extend(&p).await?;
    Part(
        &Form(mock.Finish()?, "/v1/videos/extensions", "application/json")?,
        "video[id]",
        None,
        None,
        "video-id",
    )
}
#[tokio::test]
async fn PinnedRealtimeSdpRawAndTypedMultipartWithExplicitNull() -> TestResult {
    let sdp = "v=0\r\ns=fixture\r\n";
    let answer = "v=0\r\ns=answer\r\n";
    let mut request = RealtimeCallCreateRequest {
        sdp: sdp.into(),
        session: Optional::Missing,
    };
    let mock = Mock::Reply(answer, "application/sdp")?;
    let client = mock.Client()?;
    let resources = client.Realtime().Calls();
    assert_eq!(resources.Create(&request).await?.Body(), answer.as_bytes());
    let record = mock.Finish()?;
    Head(&record, "/v1/realtime/calls", "application/sdp")?;
    assert_eq!(
        record.headers.get("content-type").map(String::as_str),
        Some("application/sdp")
    );
    assert_eq!(record.body, sdp.as_bytes());
    let mock = Mock::Reply(answer, "application/sdp")?;
    let client = mock.Client()?;
    let plan = resources.PrepareCreate(&request)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = body.Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, answer.as_bytes());
    assert!(body.IsClosed());
    Head(&mock.Finish()?, "/v1/realtime/calls", "application/sdp")?;
    let value = json!({"type":"realtime","instructions":"fixture","output_modalities":["audio"],"prompt":null});
    request.session = Optional::Value(serde_json::from_value(value.clone())?);
    let mock = Mock::Reply(answer, "application/sdp")?;
    let client = mock.Client()?;
    client.Realtime().Calls().Create(&request).await?;
    let parts = Form(mock.Finish()?, "/v1/realtime/calls", "application/sdp")?;
    Part(&parts, "sdp", None, Some("application/sdp"), sdp)?;
    let (header, actual) = parts
        .iter()
        .find(|(header, _)| header.contains("name=\"session\""))
        .ok_or("Missing session part")?;
    assert!(
        header
            .to_ascii_lowercase()
            .contains("content-type: application/json")
    );
    assert!(!header.contains("filename="));
    assert_eq!(serde_json::from_str::<Value>(actual)?, value);
    assert!(
        !parts
            .iter()
            .find(|(header, _)| header.contains("name=\"sdp\""))
            .ok_or("Missing SDP")?
            .0
            .contains("filename=")
    );
    request.session = Optional::Null;
    let mock = Mock::Reply(answer, "application/sdp")?;
    let client = mock.Client()?;
    client.Realtime().Calls().Create(&request).await?;
    Part(
        &Form(mock.Finish()?, "/v1/realtime/calls", "application/sdp")?,
        "session",
        None,
        Some("application/json"),
        "null",
    )
}
#[tokio::test]
async fn SpecialTransportGuardsRunBeforeNetwork() -> TestResult {
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithMaxUploadBytes(1)?,
    )?;
    assert!(matches!(
        client
            .Skills()
            .Versions()
            .Content()
            .PrepareRetrieve("", "1"),
        Err(Error::InvalidRequest(_))
    ));
    let request = RealtimeCallCreateRequest {
        sdp: "more-than-limit".into(),
        session: Optional::Missing,
    };
    assert!(matches!(
        client.Realtime().Calls().Create(&request).await,
        Err(Error::InvalidRequest(_))
    ));
    let bad = FileData::New("../not-a-basename", b"fixture".to_vec());
    assert!(matches!(
        client.ContentProvenanceChecks().PrepareCreate(&bad),
        Err(Error::InvalidRequest(_))
    ));
    Ok(())
}
