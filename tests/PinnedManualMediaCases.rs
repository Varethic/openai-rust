// Exact manual media fixtures derived from the pinned public SDK literal calls.
#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{CheckDecoded, Mock, PinnedWireEqual, Recorded, TestResult};
use openai::{Audio::*, Embeddings::*, Files::*, Images::*, Uploads::*};
use openai::{
    BinaryStream, Client, Config, Error, Models::Optional, NonStreamingFlag, RawResponse,
    RequestOptions, SseStream,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

#[derive(Deserialize, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Part {
    name: String,
    body: String,
    file: bool,
}
fn ExampleFile() -> FileData {
    FileData::New("upload", b"Example data".to_vec())
}
fn Head(record: &Recorded, path: &str, accept: &str) {
    assert_eq!(record.method, "POST");
    assert_eq!(record.target, path);
    assert_eq!(
        record.headers.get("accept").map(String::as_str),
        Some(accept)
    );
    assert_eq!(
        record.headers.get("x-stainless-lang").map(String::as_str),
        Some("rust")
    );
    assert_eq!(
        record.headers.get("authorization").map(String::as_str),
        Some("Bearer fixture")
    );
}
enum Expected {
    Json(Value),
    Multipart(Vec<Part>),
}
fn Wire(record: Recorded, path: &str, accept: &str, expected: &Expected) -> TestResult {
    Head(&record, path, accept);
    let content = record
        .headers
        .get("content-type")
        .ok_or("Missing content type")?;
    match expected {
        Expected::Json(value) => {
            assert!(content.starts_with("application/json"));
            assert!(PinnedWireEqual(
                &serde_json::from_slice::<Value>(&record.body)?,
                value
            ));
        }
        Expected::Multipart(parts) => {
            let boundary = content
                .strip_prefix("multipart/form-data; boundary=")
                .ok_or("Missing multipart boundary")?;
            let marker = format!("--{}", boundary.trim_matches('"'));
            let text = std::str::from_utf8(&record.body)?;
            let mut observed = Vec::new();
            for part in text.split(&marker) {
                if part.is_empty() || part == "--\r\n" || part == "--" {
                    continue;
                }
                let (headers, value) = part
                    .strip_prefix("\r\n")
                    .ok_or("Part prefix")?
                    .split_once("\r\n\r\n")
                    .ok_or("Part header")?;
                let disposition = headers
                    .lines()
                    .find(|line| {
                        line.to_ascii_lowercase()
                            .starts_with("content-disposition:")
                    })
                    .ok_or("Missing disposition")?;
                let name = disposition
                    .split("; ")
                    .find_map(|s| s.strip_prefix("name=\"").and_then(|s| s.strip_suffix('"')))
                    .ok_or("Missing name")?;
                let file = disposition.contains("filename=");
                if file {
                    assert!(disposition.contains("filename=\"upload\""));
                    assert!(
                        headers
                            .to_ascii_lowercase()
                            .contains("content-type: application/octet-stream")
                    );
                }
                observed.push(Part {
                    name: name.into(),
                    body: value.strip_suffix("\r\n").ok_or("Part suffix")?.into(),
                    file,
                });
            }
            let mut comparable: Vec<_> = parts.iter().map(|p| (&p.name, &p.body, p.file)).collect();
            comparable.sort();
            let mut actual: Vec<_> = observed
                .iter()
                .map(|p| (&p.name, &p.body, p.file))
                .collect();
            actual.sort();
            assert_eq!(actual, comparable);
        }
    }
    Ok(())
}
async fn Read(
    mut stream: BinaryStream,
    response: &str,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    assert!(!stream.IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = stream.Next().await? {
        bytes.extend(chunk)
    }
    assert!(stream.IsClosed());
    assert_eq!(bytes, response.as_bytes());
    Ok(bytes)
}
fn Typed<T: Serialize>(value: T, response: &str) -> TestResult {
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(response)?,
    )
}
fn Raw<T: Serialize + DeserializeOwned>(raw: RawResponse, response: &str) -> TestResult {
    assert_eq!(raw.Body(), response.as_bytes());
    Typed(raw.Parse::<T>()?, response)
}
async fn OpenTyped<T: Serialize + DeserializeOwned>(
    opened: BinaryStream,
    response: &str,
) -> TestResult {
    Typed(
        serde_json::from_slice::<T>(&Read(opened, response).await?)?,
        response,
    )
}

#[tokio::test]
async fn PinnedManualLiteral043028327D994A26() -> TestResult {
    let request: EmbeddingCreateRequest = serde_json::from_str(
        r#"{"dimensions":1,"encoding_format":"float","input":"The quick brown fox jumped over the lazy dog","model":"text-embedding-3-small","user":"user-1234"}"#,
    )?;
    let response = r#"{"object":"list","model":"text-embedding-3-small","data":[{"object":"embedding","index":0,"embedding":[1.0]}],"usage":{"prompt_tokens":1,"total_tokens":1}}"#;
    let wire = Expected::Json(serde_json::from_str(
        r#"{"dimensions":1,"encoding_format":"float","input":"The quick brown fox jumped over the lazy dog","model":"text-embedding-3-small","user":"user-1234"}"#,
    )?);
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let direct: EmbeddingResponse = client.Embeddings().Create(&request).await?;
    assert_eq!(direct.data.len(), 1);
    assert_eq!(direct.data[0].embedding.ToFloats()?, vec![1.0]);
    Wire(mock.Finish()?, "/v1/embeddings", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let raw = client.Embeddings().CreateRawParsed(&request).await?;
    assert_eq!(raw.Raw().Body(), response.as_bytes());
    let parsed = raw.Parse()?;
    assert_eq!(parsed, direct);
    Wire(mock.Finish()?, "/v1/embeddings", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut opened = client
        .Embeddings()
        .OpenCreate(&request, &RequestOptions::default())
        .await?;
    assert!(!opened.Stream().IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = opened.Stream().Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(opened.Stream().IsClosed());
    assert_eq!(opened.ParseBody(&bytes)?, direct);
    Wire(mock.Finish()?, "/v1/embeddings", "application/json", &wire)?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral08212C82D79B880F() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.submit_tool_outputs")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let client = Client::New(config.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let request: openai::ExtraResources::GenBetaThreadsRunsSubmitToolOutputsRequest =
        serde_json::from_str(r#"{"stream":true,"tool_outputs":[{}]}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().SubmitToolOutputsStream("thread_id","",&request).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral0A9E629F3067F440() -> TestResult {
    let mut request = TranscriptionRequest::New("gpt-transcribe", ExampleFile());
    request.chunkingStrategy = Some(serde_json::from_str(r#""auto""#)?);
    request.include = Some(serde_json::from_str(r#"["logprobs"]"#)?);
    request.keywords = Some(serde_json::from_str(r#"["string"]"#)?);
    request.knownSpeakerNames = Some(serde_json::from_str(r#"["string"]"#)?);
    request.knownSpeakerReferences = Some(serde_json::from_str(r#"["string"]"#)?);
    request.language = Some(serde_json::from_str(r#""language""#)?);
    request.languages = Some(serde_json::from_str(r#"["string"]"#)?);
    request.prompt = Some(serde_json::from_str(r#""prompt""#)?);
    request.responseFormat = Some(serde_json::from_str(r#""json""#)?);
    request.temperature = Some(serde_json::from_str(r#"0"#)?);
    request.timestampGranularities = Some(serde_json::from_str(r#"["word"]"#)?);
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"chunking_strategy","body":"auto","file":false},{"name":"file","body":"Example data","file":true},{"name":"include[]","body":"logprobs","file":false},{"name":"keywords[]","body":"string","file":false},{"name":"known_speaker_names[]","body":"string","file":false},{"name":"known_speaker_references[]","body":"string","file":false},{"name":"language","body":"language","file":false},{"name":"languages[]","body":"string","file":false},{"name":"model","body":"gpt-transcribe","file":false},{"name":"prompt","body":"prompt","file":false},{"name":"response_format","body":"json","file":false},{"name":"stream","body":"true","file":false},{"name":"temperature","body":"0.0","file":false},{"name":"timestamp_granularities[]","body":"word","file":false}]"#,
    )?);
    let event =
        r#"{"type":"transcript.text.delta","delta":"fixture","logprobs":null,"segment_id":null}"#;
    let fixture = format!("data: {event}\r\n\r\ndata: [DONE]\r\n\r\n");
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .Audio()
        .Transcriptions()
        .CreateStream(request)
        .await?;
    assert!(!stream.IsClosed());
    let parsed: TranscriptionStreamEvent = stream.NextJson().await?.ok_or("Missing event")?;
    Typed(parsed, event)?;
    stream.Close();
    assert!(stream.IsClosed());
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "text/event-stream",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral129FABFAA4B783D2() -> TestResult {
    let request: SpeechRequest = serde_json::from_str(
        r#"{"input":"input","instructions":"instructions","model":"gpt-4o-mini-tts","response_format":"mp3","speed":0.25,"stream_format":"sse","voice":"ash"}"#,
    )?;
    let response = r#"{"foo":"bar"}"#;
    let wire = Expected::Json(serde_json::from_str(
        r#"{"input":"input","instructions":"instructions","model":"gpt-4o-mini-tts","response_format":"mp3","speed":0.25,"stream_format":"sse","voice":"ash"}"#,
    )?);
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let binary: RawResponse = client.Audio().Speech().Create(&request).await?;
    assert_eq!(binary.Parse::<Value>()?, json!({"foo":"bar"}));
    assert_eq!(binary.Body(), response.as_bytes());
    Wire(
        mock.Finish()?,
        "/v1/audio/speech",
        "application/octet-stream",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    Read(client.Audio().Speech().Open(&request).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/speech",
        "application/octet-stream",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral15671CD38E27AF2A() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let resource = client.Uploads().Parts();
    let options = RequestOptions::default();
    assert!(
        matches!(resource.Create("",ExampleFile()).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `upload_id` but received ''")
    );
    assert!(
        matches!(resource.CreateRaw("",ExampleFile()).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `upload_id` but received ''")
    );
    assert!(
        matches!(resource.OpenCreate("",ExampleFile(),&options).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `upload_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral2E863BBF0DD54296() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.submit_tool_outputs")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let client = Client::New(config.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let request: openai::ExtraResources::GenBetaThreadsRunsSubmitToolOutputsRequest =
        serde_json::from_str(r#"{"stream":true,"tool_outputs":[{}]}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().SubmitToolOutputsStream("","run_id",&request).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral34915BEC2C1DF677() -> TestResult {
    let request = VoiceCreateRequest::AudioSample {
        audioSample: ExampleFile(),
        consent: "consent".into(),
        name: "x".into(),
        includeType: true,
    };
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"audio_sample","body":"Example data","file":true},{"name":"consent","body":"consent","file":false},{"name":"name","body":"x","file":false},{"name":"type","body":"audio_sample","file":false}]"#,
    )?);
    let response =
        r#"{"id":"voice","created_at":1,"name":"x","object":"audio.voice","type":"audio_sample"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    let direct = resource.Create(request.clone()).await?;
    let direct: Voice = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    Raw::<Voice>(
        resource.CreateRaw(request.clone(), &options).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    OpenTyped::<Voice>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral3C60C2997F63CDEB() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let client = Client::New(config.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let request: openai::ExtraResources::GenBetaThreadsRunsCreateRequest =
        serde_json::from_str(r#"{"assistant_id":"assistant_id","stream":true}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().CreateStream("",&request).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 1]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral3F8247D6A04173BF() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let request: openai::StrictStableResources::GenResponsesRetrieveRequest =
        serde_json::from_str(r#"{"stream":true}"#)?;
    assert!(
        matches!(client.StrictStable().Responses().RetrieveStream("",&request).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral40E43679592C3655() -> TestResult {
    let mut request = FileCreateRequest::New(ExampleFile(), FilePurpose::Assistants);
    request.expiresAfter = Some(ExpiresAfter::FromCreation(3600));
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"expires_after[anchor]","body":"created_at","file":false},{"name":"expires_after[seconds]","body":"3600","file":false},{"name":"file","body":"Example data","file":true},{"name":"purpose","body":"assistants","file":false}]"#,
    )?);
    let response = r#"{"id":"file","object":"file","bytes":12,"created_at":1,"filename":"upload","purpose":"assistants","status":"processed"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Files();
    let direct = resource.Create(request.clone()).await?;
    let direct: FileObject = direct;
    Typed(direct, response)?;
    Wire(mock.Finish()?, "/v1/files", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Files();
    Raw::<FileObject>(resource.CreateRaw(request.clone()).await?, response)?;
    Wire(mock.Finish()?, "/v1/files", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Files();
    OpenTyped::<FileObject>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(mock.Finish()?, "/v1/files", "application/json", &wire)?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral4253D970EB5A6195() -> TestResult {
    let request = TranscriptionRequest::New("gpt-transcribe", ExampleFile());
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"file","body":"Example data","file":true},{"name":"model","body":"gpt-transcribe","file":false}]"#,
    )?);
    let response = r#"{"text":"fixture"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Transcriptions();
    let direct = resource
        .CreateWithFlag(request.clone(), NonStreamingFlag::Omitted)
        .await?;
    let TranscriptionResult::Json(direct) = direct else {
        return Err("Expected JSON response".into());
    };
    let direct: Transcription = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Transcriptions();
    Raw::<Transcription>(
        resource
            .CreateRawWithFlag(request.clone(), NonStreamingFlag::Omitted, &options)
            .await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Transcriptions();
    OpenTyped::<Transcription>(
        resource
            .OpenCreate(request, NonStreamingFlag::Omitted, &options)
            .await?,
        response,
    )
    .await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral459BFE5DE3E2DC96() -> TestResult {
    let request: EmbeddingCreateRequest = serde_json::from_str(
        r#"{"input":"The quick brown fox jumped over the lazy dog","model":"text-embedding-3-small"}"#,
    )?;
    let response = r#"{"object":"list","model":"text-embedding-3-small","data":[{"object":"embedding","index":0,"embedding":"AACAPw=="}],"usage":{"prompt_tokens":1,"total_tokens":1}}"#;
    let wire = Expected::Json(serde_json::from_str(
        r#"{"input":"The quick brown fox jumped over the lazy dog","model":"text-embedding-3-small","encoding_format":"base64"}"#,
    )?);
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let direct: EmbeddingResponse = client.Embeddings().Create(&request).await?;
    assert_eq!(direct.data.len(), 1);
    assert_eq!(direct.data[0].embedding.ToFloats()?, vec![1.0]);
    Wire(mock.Finish()?, "/v1/embeddings", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let raw = client.Embeddings().CreateRawParsed(&request).await?;
    assert_eq!(raw.Raw().Body(), response.as_bytes());
    let parsed = raw.Parse()?;
    assert_eq!(parsed, direct);
    Wire(mock.Finish()?, "/v1/embeddings", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut opened = client
        .Embeddings()
        .OpenCreate(&request, &RequestOptions::default())
        .await?;
    assert!(!opened.Stream().IsClosed());
    let mut bytes = vec![];
    while let Some(chunk) = opened.Stream().Next().await? {
        bytes.extend(chunk)
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(opened.Stream().IsClosed());
    assert_eq!(opened.ParseBody(&bytes)?, direct);
    Wire(mock.Finish()?, "/v1/embeddings", "application/json", &wire)?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral5605902F32566392() -> TestResult {
    let request = VoiceCreateRequest::AudioSample {
        audioSample: ExampleFile(),
        consent: "consent".into(),
        name: "x".into(),
        includeType: false,
    };
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"audio_sample","body":"Example data","file":true},{"name":"consent","body":"consent","file":false},{"name":"name","body":"x","file":false}]"#,
    )?);
    let response =
        r#"{"id":"voice","created_at":1,"name":"x","object":"audio.voice","type":"audio_sample"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    let direct = resource.Create(request.clone()).await?;
    let direct: Voice = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    Raw::<Voice>(
        resource.CreateRaw(request.clone(), &options).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    OpenTyped::<Voice>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral5D4AAC32F619DF92() -> TestResult {
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"data","body":"Example data","file":true}]"#,
    )?);
    let response =
        r#"{"id":"part","object":"upload.part","created_at":1,"upload_id":"upload_abc123"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Uploads().Parts();
    let direct = resource.Create("upload_abc123", ExampleFile()).await?;
    let direct: UploadPart = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/uploads/upload_abc123/parts",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Uploads().Parts();
    Raw::<UploadPart>(
        resource.CreateRaw("upload_abc123", ExampleFile()).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/uploads/upload_abc123/parts",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Uploads().Parts();
    OpenTyped::<UploadPart>(
        resource
            .OpenCreate("upload_abc123", ExampleFile(), &options)
            .await?,
        response,
    )
    .await?;
    Wire(
        mock.Finish()?,
        "/v1/uploads/upload_abc123/parts",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral621C8714A28EF863() -> TestResult {
    let mut request = ImageEditRequest::New("Add a watercolor effect to this image");
    request.settings = serde_json::from_str(
        r#"{"model":"gpt-image-2.6-flare","quality":"high","size":"1024x1024"}"#,
    )?;
    request.previousRequestId = Some(serde_json::from_str(r#""req_123""#)?);
    let wire = Expected::Json(serde_json::from_str(
        r#"{"model":"gpt-image-2.6-flare","previous_request_id":"req_123","prompt":"Add a watercolor effect to this image","quality":"high","size":"1024x1024","stream":true}"#,
    )?);
    let event = r#"{"type":"image_edit.partial_image","b64_json":"YQ==","background":"transparent","created_at":1,"output_format":"png","partial_image_index":0,"quality":"high","size":"1024x1024"}"#;
    let fixture = format!("data: {event}\r\n\r\ndata: [DONE]\r\n\r\n");
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client.Images().EditStream(request).await?;
    assert!(!stream.IsClosed());
    let parsed: ImageStreamEvent = stream.NextJson().await?.ok_or("Missing event")?;
    Typed(parsed, event)?;
    stream.Close();
    assert!(stream.IsClosed());
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "text/event-stream",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral6275A5C2DC2A45A0() -> TestResult {
    let request = VoiceCreateRequest::Prompt {
        name: "x".into(),
        prompt: "prompt".into(),
        model: None,
        scriptHint: None,
    };
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"name","body":"x","file":false},{"name":"prompt","body":"prompt","file":false},{"name":"type","body":"prompt","file":false}]"#,
    )?);
    let response =
        r#"{"id":"voice","created_at":1,"name":"x","object":"audio.voice","type":"prompt"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    let direct = resource.Create(request.clone()).await?;
    let direct: Voice = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    Raw::<Voice>(
        resource.CreateRaw(request.clone(), &options).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    OpenTyped::<Voice>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral67A4141E80C453D0() -> TestResult {
    let request = VoiceCreateRequest::Prompt {
        name: "x".into(),
        prompt: "prompt".into(),
        model: Some("auto".into()),
        scriptHint: Some("script_hint".into()),
    };
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"model","body":"auto","file":false},{"name":"name","body":"x","file":false},{"name":"prompt","body":"prompt","file":false},{"name":"script_hint","body":"script_hint","file":false},{"name":"type","body":"prompt","file":false}]"#,
    )?);
    let response =
        r#"{"id":"voice","created_at":1,"name":"x","object":"audio.voice","type":"prompt"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    let direct = resource.Create(request.clone()).await?;
    let direct: Voice = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    Raw::<Voice>(
        resource.CreateRaw(request.clone(), &options).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Voices();
    OpenTyped::<Voice>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voices",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral6B164A7A5B46764D() -> TestResult {
    let request = TranscriptionRequest::New("gpt-transcribe", ExampleFile());
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"file","body":"Example data","file":true},{"name":"model","body":"gpt-transcribe","file":false},{"name":"stream","body":"true","file":false}]"#,
    )?);
    let event =
        r#"{"type":"transcript.text.delta","delta":"fixture","logprobs":null,"segment_id":null}"#;
    let fixture = format!("data: {event}\r\n\r\ndata: [DONE]\r\n\r\n");
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client
        .Audio()
        .Transcriptions()
        .CreateStream(request)
        .await?;
    assert!(!stream.IsClosed());
    let parsed: TranscriptionStreamEvent = stream.NextJson().await?.ok_or("Missing event")?;
    Typed(parsed, event)?;
    stream.Close();
    assert!(stream.IsClosed());
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "text/event-stream",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral80E2BA1983CDF7F2() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.images.create_variation")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let mut request = ImageVariationRequest::New(ExampleFile());
    request.model = Optional::Value(serde_json::from_str(r#""gpt-image-1.5""#)?);
    request.n = Optional::Value(serde_json::from_str(r#"1"#)?);
    request.responseFormat = Optional::Value(serde_json::from_str(r#""url""#)?);
    request.size = Optional::Value(serde_json::from_str(r#""1024x1024""#)?);
    request.user = Some(serde_json::from_str(r#""user-1234""#)?);
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"image","body":"Example data","file":true},{"name":"model","body":"gpt-image-1.5","file":false},{"name":"n","body":"1","file":false},{"name":"response_format","body":"url","file":false},{"name":"size","body":"1024x1024","file":false},{"name":"user","body":"user-1234","file":false}]"#,
    )?);
    let response = r#"{"created":1,"data":[{"url":"https://example.test/image"}]}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Images();
    let direct = resource.CreateVariation(request.clone()).await?;
    let direct: ImagesResponse = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/images/variations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Images();
    Raw::<ImagesResponse>(
        resource
            .CreateVariationRaw(request.clone(), &options)
            .await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/images/variations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Images();
    OpenTyped::<ImagesResponse>(resource.OpenVariation(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/images/variations",
        "application/json",
        &wire,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral8E2E0C75E2051544() -> TestResult {
    let mut request = ImageEditRequest::New("Add a watercolor effect to this image");
    request.settings = serde_json::from_str(
        r#"{"background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"model":"gpt-image-2.6-flare","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"high","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","user":"user-1234"}"#,
    )?;
    request.image = Some(ImageFiles::Single(ExampleFile()));
    request.markup = Some(ExampleFile());
    request.mask = Some(ExampleFile());
    request.encryptedEditState = Some(serde_json::from_str(r#""encrypted_edit_state""#)?);
    request.images = Some(serde_json::from_str(
        r#"[{"file_id":"file-abc123","image_url":"https://example.com/source-image.png"}]"#,
    )?);
    request.inputFidelity = Optional::Value(serde_json::from_str(r#""high""#)?);
    request.moderation = Some(serde_json::from_str(r#""auto""#)?);
    request.previousRequestId = Some(serde_json::from_str(r#""req_123""#)?);
    request.store = Some(serde_json::from_str(r#"true"#)?);
    request.svg = Optional::Value(serde_json::from_str(
        r#"{"model":"x","reasoning":{"effort":"none"}}"#,
    )?);
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"background","body":"transparent","file":false},{"name":"complexity","body":"low","file":false},{"name":"encrypted_edit_state","body":"encrypted_edit_state","file":false},{"name":"frame_count","body":"2","file":false},{"name":"frame_duration_ms","body":"20","file":false},{"name":"image","body":"Example data","file":true},{"name":"images[][file_id]","body":"file-abc123","file":false},{"name":"images[][image_url]","body":"https://example.com/source-image.png","file":false},{"name":"input_fidelity","body":"high","file":false},{"name":"markup","body":"Example data","file":true},{"name":"mask","body":"Example data","file":true},{"name":"model","body":"gpt-image-2.6-flare","file":false},{"name":"moderation","body":"auto","file":false},{"name":"n","body":"1","file":false},{"name":"output_compression","body":"100","file":false},{"name":"output_format","body":"png","file":false},{"name":"partial_images","body":"1","file":false},{"name":"previous_request_id","body":"req_123","file":false},{"name":"prompt","body":"Add a watercolor effect to this image","file":false},{"name":"quality","body":"high","file":false},{"name":"response_format","body":"url","file":false},{"name":"safety_identifier","body":"user-1234","file":false},{"name":"size","body":"1024x1024","file":false},{"name":"store","body":"true","file":false},{"name":"stream","body":"true","file":false},{"name":"svg[model]","body":"x","file":false},{"name":"svg[reasoning][effort]","body":"none","file":false},{"name":"user","body":"user-1234","file":false}]"#,
    )?);
    let event = r#"{"type":"image_edit.partial_image","b64_json":"YQ==","background":"transparent","created_at":1,"output_format":"png","partial_image_index":0,"quality":"high","size":"1024x1024"}"#;
    let fixture = format!("data: {event}\r\n\r\ndata: [DONE]\r\n\r\n");
    let mock = Mock::Sse(&fixture)?;
    let client = mock.Client()?;
    let mut stream: SseStream = client.Images().EditStream(request).await?;
    assert!(!stream.IsClosed());
    let parsed: ImageStreamEvent = stream.NextJson().await?.ok_or("Missing event")?;
    Typed(parsed, event)?;
    stream.Close();
    assert!(stream.IsClosed());
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "text/event-stream",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral98F7D5787E8A8F89() -> TestResult {
    let request: SpeechRequest =
        serde_json::from_str(r#"{"input":"input","model":"gpt-4o-mini-tts","voice":"ash"}"#)?;
    let response = r#"{"foo":"bar"}"#;
    let wire = Expected::Json(serde_json::from_str(
        r#"{"input":"input","model":"gpt-4o-mini-tts","voice":"ash"}"#,
    )?);
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let binary: RawResponse = client.Audio().Speech().Create(&request).await?;
    assert_eq!(binary.Parse::<Value>()?, json!({"foo":"bar"}));
    assert_eq!(binary.Body(), response.as_bytes());
    Wire(
        mock.Finish()?,
        "/v1/audio/speech",
        "application/octet-stream",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    Read(client.Audio().Speech().Open(&request).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/speech",
        "application/octet-stream",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteral99663443F9B40F24() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let request: openai::IndexedResources::GenBetaResponsesRetrieveRequest =
        serde_json::from_str(r#"{"stream":true}"#)?;
    assert!(
        matches!(client.Beta().Responses().RetrieveStream("",&request).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralA83038C6631512C4() -> TestResult {
    let request = VoiceConsentCreateRequest {
        language: "language".into(),
        name: "name".into(),
        recording: ExampleFile(),
    };
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"language","body":"language","file":false},{"name":"name","body":"name","file":false},{"name":"recording","body":"Example data","file":true}]"#,
    )?);
    let response = r#"{"id":"consent","created_at":1,"language":"language","name":"name","object":"audio.voice_consent"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().VoiceConsents();
    let direct = resource.Create(request.clone()).await?;
    let direct: VoiceConsent = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voice_consents",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().VoiceConsents();
    Raw::<VoiceConsent>(
        resource.CreateRaw(request.clone(), &options).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voice_consents",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().VoiceConsents();
    OpenTyped::<VoiceConsent>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/voice_consents",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralB90F070752B4E270() -> TestResult {
    let mut request = ImageEditRequest::New("Add a watercolor effect to this image");
    request.settings = serde_json::from_str(
        r#"{"model":"gpt-image-2.6-flare","quality":"high","size":"1024x1024"}"#,
    )?;
    request.previousRequestId = Some(serde_json::from_str(r#""req_123""#)?);
    let wire = Expected::Json(serde_json::from_str(
        r#"{"model":"gpt-image-2.6-flare","previous_request_id":"req_123","prompt":"Add a watercolor effect to this image","quality":"high","size":"1024x1024"}"#,
    )?);
    let response = r#"{"created":1,"data":[{"url":"https://example.test/image"}]}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Images();
    let direct = resource
        .EditWithFlag(request.clone(), NonStreamingFlag::Omitted)
        .await?;
    let direct: ImagesResponse = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Images();
    Raw::<ImagesResponse>(
        resource
            .EditRawWithFlag(request.clone(), NonStreamingFlag::Omitted, &options)
            .await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Images();
    OpenTyped::<ImagesResponse>(
        resource
            .OpenEdit(request, NonStreamingFlag::Omitted, &options)
            .await?,
        response,
    )
    .await?;
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralBA09E4D010D99203() -> TestResult {
    let mut request = ImageEditRequest::New("Add a watercolor effect to this image");
    request.settings = serde_json::from_str(
        r#"{"background":"transparent","complexity":"low","frame_count":2,"frame_duration_ms":20,"model":"gpt-image-2.6-flare","n":1,"output_compression":100,"output_format":"png","partial_images":1,"quality":"high","response_format":"url","safety_identifier":"user-1234","size":"1024x1024","user":"user-1234"}"#,
    )?;
    request.image = Some(ImageFiles::Single(ExampleFile()));
    request.markup = Some(ExampleFile());
    request.mask = Some(ExampleFile());
    request.encryptedEditState = Some(serde_json::from_str(r#""encrypted_edit_state""#)?);
    request.images = Some(serde_json::from_str(
        r#"[{"file_id":"file-abc123","image_url":"https://example.com/source-image.png"}]"#,
    )?);
    request.inputFidelity = Optional::Value(serde_json::from_str(r#""high""#)?);
    request.moderation = Some(serde_json::from_str(r#""auto""#)?);
    request.previousRequestId = Some(serde_json::from_str(r#""req_123""#)?);
    request.store = Some(serde_json::from_str(r#"true"#)?);
    request.svg = Optional::Value(serde_json::from_str(
        r#"{"model":"x","reasoning":{"effort":"none"}}"#,
    )?);
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"background","body":"transparent","file":false},{"name":"complexity","body":"low","file":false},{"name":"encrypted_edit_state","body":"encrypted_edit_state","file":false},{"name":"frame_count","body":"2","file":false},{"name":"frame_duration_ms","body":"20","file":false},{"name":"image","body":"Example data","file":true},{"name":"images[][file_id]","body":"file-abc123","file":false},{"name":"images[][image_url]","body":"https://example.com/source-image.png","file":false},{"name":"input_fidelity","body":"high","file":false},{"name":"markup","body":"Example data","file":true},{"name":"mask","body":"Example data","file":true},{"name":"model","body":"gpt-image-2.6-flare","file":false},{"name":"moderation","body":"auto","file":false},{"name":"n","body":"1","file":false},{"name":"output_compression","body":"100","file":false},{"name":"output_format","body":"png","file":false},{"name":"partial_images","body":"1","file":false},{"name":"previous_request_id","body":"req_123","file":false},{"name":"prompt","body":"Add a watercolor effect to this image","file":false},{"name":"quality","body":"high","file":false},{"name":"response_format","body":"url","file":false},{"name":"safety_identifier","body":"user-1234","file":false},{"name":"size","body":"1024x1024","file":false},{"name":"store","body":"true","file":false},{"name":"stream","body":"false","file":false},{"name":"svg[model]","body":"x","file":false},{"name":"svg[reasoning][effort]","body":"none","file":false},{"name":"user","body":"user-1234","file":false}]"#,
    )?);
    let response = r#"{"created":1,"data":[{"url":"https://example.test/image"}]}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Images();
    let direct = resource
        .EditWithFlag(request.clone(), NonStreamingFlag::ExplicitFalse)
        .await?;
    let direct: ImagesResponse = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Images();
    Raw::<ImagesResponse>(
        resource
            .EditRawWithFlag(request.clone(), NonStreamingFlag::ExplicitFalse, &options)
            .await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Images();
    OpenTyped::<ImagesResponse>(
        resource
            .OpenEdit(request, NonStreamingFlag::ExplicitFalse, &options)
            .await?,
        response,
    )
    .await?;
    Wire(
        mock.Finish()?,
        "/v1/images/edits",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralC08D6564C093BE07() -> TestResult {
    let mut request = TranscriptionRequest::New("gpt-transcribe", ExampleFile());
    request.chunkingStrategy = Some(serde_json::from_str(r#""auto""#)?);
    request.include = Some(serde_json::from_str(r#"["logprobs"]"#)?);
    request.keywords = Some(serde_json::from_str(r#"["string"]"#)?);
    request.knownSpeakerNames = Some(serde_json::from_str(r#"["string"]"#)?);
    request.knownSpeakerReferences = Some(serde_json::from_str(r#"["string"]"#)?);
    request.language = Some(serde_json::from_str(r#""language""#)?);
    request.languages = Some(serde_json::from_str(r#"["string"]"#)?);
    request.prompt = Some(serde_json::from_str(r#""prompt""#)?);
    request.responseFormat = Some(serde_json::from_str(r#""json""#)?);
    request.temperature = Some(serde_json::from_str(r#"0"#)?);
    request.timestampGranularities = Some(serde_json::from_str(r#"["word"]"#)?);
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"chunking_strategy","body":"auto","file":false},{"name":"file","body":"Example data","file":true},{"name":"include[]","body":"logprobs","file":false},{"name":"keywords[]","body":"string","file":false},{"name":"known_speaker_names[]","body":"string","file":false},{"name":"known_speaker_references[]","body":"string","file":false},{"name":"language","body":"language","file":false},{"name":"languages[]","body":"string","file":false},{"name":"model","body":"gpt-transcribe","file":false},{"name":"prompt","body":"prompt","file":false},{"name":"response_format","body":"json","file":false},{"name":"stream","body":"false","file":false},{"name":"temperature","body":"0.0","file":false},{"name":"timestamp_granularities[]","body":"word","file":false}]"#,
    )?);
    let response = r#"{"text":"fixture"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Transcriptions();
    let direct = resource
        .CreateWithFlag(request.clone(), NonStreamingFlag::ExplicitFalse)
        .await?;
    let TranscriptionResult::Json(direct) = direct else {
        return Err("Expected JSON response".into());
    };
    let direct: Transcription = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Transcriptions();
    Raw::<Transcription>(
        resource
            .CreateRawWithFlag(request.clone(), NonStreamingFlag::ExplicitFalse, &options)
            .await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Audio().Transcriptions();
    OpenTyped::<Transcription>(
        resource
            .OpenCreate(request, NonStreamingFlag::ExplicitFalse, &options)
            .await?,
        response,
    )
    .await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/transcriptions",
        "application/json",
        &wire,
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralC4E51E3B65F8D672() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.audio.translations.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let mut request = TranslationRequest::New("whisper-1", ExampleFile());
    request.prompt = Some(serde_json::from_str(r#""prompt""#)?);
    request.responseFormat = Some(serde_json::from_str(r#""json""#)?);
    request.temperature = Some(serde_json::from_str(r#"0"#)?);
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"file","body":"Example data","file":true},{"name":"model","body":"whisper-1","file":false},{"name":"prompt","body":"prompt","file":false},{"name":"response_format","body":"json","file":false},{"name":"temperature","body":"0.0","file":false}]"#,
    )?);
    let response = r#"{"text":"fixture"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Audio().Translations();
    let direct = resource.Create(request.clone()).await?;
    let TranslationResult::Json(direct) = direct else {
        return Err("Expected JSON response".into());
    };
    let direct: Translation = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/translations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Audio().Translations();
    Raw::<Translation>(
        resource.CreateRaw(request.clone(), &options).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/translations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Audio().Translations();
    OpenTyped::<Translation>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/translations",
        "application/json",
        &wire,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralDFB57D4A35DCC952() -> TestResult {
    let request = FileCreateRequest::New(ExampleFile(), FilePurpose::Assistants);
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"file","body":"Example data","file":true},{"name":"purpose","body":"assistants","file":false}]"#,
    )?);
    let response = r#"{"id":"file","object":"file","bytes":12,"created_at":1,"filename":"upload","purpose":"assistants","status":"processed"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Files();
    let direct = resource.Create(request.clone()).await?;
    let direct: FileObject = direct;
    Typed(direct, response)?;
    Wire(mock.Finish()?, "/v1/files", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Files();
    Raw::<FileObject>(resource.CreateRaw(request.clone()).await?, response)?;
    Wire(mock.Finish()?, "/v1/files", "application/json", &wire)?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let resource = client.Files();
    OpenTyped::<FileObject>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(mock.Finish()?, "/v1/files", "application/json", &wire)?;
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralE24F518C3488E3CA() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.images.create_variation")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let request = ImageVariationRequest::New(ExampleFile());
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"image","body":"Example data","file":true}]"#,
    )?);
    let response = r#"{"created":1,"data":[{"url":"https://example.test/image"}]}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Images();
    let direct = resource.CreateVariation(request.clone()).await?;
    let direct: ImagesResponse = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/images/variations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Images();
    Raw::<ImagesResponse>(
        resource
            .CreateVariationRaw(request.clone(), &options)
            .await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/images/variations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Images();
    OpenTyped::<ImagesResponse>(resource.OpenVariation(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/images/variations",
        "application/json",
        &wire,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedManualLiteralE5D72A532607B8D5() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.audio.translations.create")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let request = TranslationRequest::New("whisper-1", ExampleFile());
    let wire = Expected::Multipart(serde_json::from_str(
        r#"[{"name":"file","body":"Example data","file":true},{"name":"model","body":"whisper-1","file":false}]"#,
    )?);
    let response = r#"{"text":"fixture"}"#;
    let options = RequestOptions::default();
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Audio().Translations();
    let direct = resource.Create(request.clone()).await?;
    let TranslationResult::Json(direct) = direct else {
        return Err("Expected JSON response".into());
    };
    let direct: Translation = direct;
    Typed(direct, response)?;
    Wire(
        mock.Finish()?,
        "/v1/audio/translations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Audio().Translations();
    Raw::<Translation>(
        resource.CreateRaw(request.clone(), &options).await?,
        response,
    )?;
    Wire(
        mock.Finish()?,
        "/v1/audio/translations",
        "application/json",
        &wire,
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let resource = client.Audio().Translations();
    OpenTyped::<Translation>(resource.OpenCreate(request, &options).await?, response).await?;
    Wire(
        mock.Finish()?,
        "/v1/audio/translations",
        "application/json",
        &wire,
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
