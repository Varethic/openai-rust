use openai::Audio::*;
use openai::Files::FileData;
use openai::Images::*;
use openai::Models::Optional;
use openai::{Client, Config, Error};
use serde_json::{Value, json};
use std::time::Duration;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    task::JoinHandle,
    time::timeout,
};

struct Observed {
    requestLine: String,
    headers: std::collections::HashMap<String, String>,
    body: Vec<u8>,
}

struct Reply {
    status: u16,
    headers: Vec<(&'static str, String)>,
    body: Vec<u8>,
    delay: Duration,
    fragment: bool,
}

impl Reply {
    fn New(status: u16, body: &str) -> Self {
        Self {
            status,
            headers: vec![("Content-Type", "application/json".into())],
            body: body.as_bytes().to_vec(),
            delay: Duration::ZERO,
            fragment: false,
        }
    }

    fn Header(mut self, name: &'static str, value: &str) -> Self {
        self.headers
            .retain(|(existing, _)| !existing.eq_ignore_ascii_case(name));
        self.headers.push((name, value.into()));
        self
    }
}

async fn ReadRequest(socket: &mut TcpStream) -> Observed {
    let mut bytes = Vec::new();
    let mut buffer = [0u8; 4096];
    let headerEnd = loop {
        if let Some(index) = bytes.windows(4).position(|part| part == b"\r\n\r\n") {
            break index + 4;
        }
        let count = socket.read(&mut buffer).await.unwrap();
        assert!(count > 0 && bytes.len() < 64 * 1024);
        bytes.extend_from_slice(&buffer[..count]);
    };
    let head = std::str::from_utf8(&bytes[..headerEnd]).unwrap();
    let mut lines = head.split("\r\n");
    let requestLine = lines.next().unwrap().to_owned();
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.to_ascii_lowercase(), value.trim().to_owned()))
        .collect::<std::collections::HashMap<_, _>>();
    let length = headers
        .get("content-length")
        .map(|s| s.parse::<usize>().unwrap())
        .unwrap_or(0);
    assert!(length < 1024 * 1024);
    while bytes.len() < headerEnd + length {
        let count = socket.read(&mut buffer).await.unwrap();
        assert!(count > 0);
        bytes.extend_from_slice(&buffer[..count]);
    }
    Observed {
        requestLine,
        headers,
        body: bytes[headerEnd..headerEnd + length].to_vec(),
    }
}

async fn StartServer(replies: Vec<Reply>) -> (String, JoinHandle<Vec<Observed>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        let mut records = Vec::new();
        for reply in replies {
            let (mut socket, _) = timeout(Duration::from_secs(5), listener.accept())
                .await
                .unwrap()
                .unwrap();
            let record = timeout(Duration::from_secs(5), ReadRequest(&mut socket))
                .await
                .unwrap();
            records.push(record);
            if !reply.delay.is_zero() {
                tokio::time::sleep(reply.delay).await;
            }
            let mut head = format!(
                "HTTP/1.1 {} fixture\r\nConnection: close\r\nContent-Length: {}\r\n",
                reply.status,
                reply.body.len()
            );
            for (name, value) in reply.headers {
                head.push_str(&format!("{name}: {value}\r\n"));
            }
            head.push_str("\r\n");
            if socket.write_all(head.as_bytes()).await.is_ok() {
                if reply.fragment {
                    for byte in reply.body {
                        if socket.write_all(&[byte]).await.is_err() {
                            break;
                        }
                    }
                } else {
                    let _ = socket.write_all(&reply.body).await;
                }
            }
            let _ = socket.shutdown().await;
        }
        records
    });
    (format!("http://{address}/v1"), task)
}

async fn Observations(task: JoinHandle<Vec<Observed>>) -> Vec<Observed> {
    timeout(Duration::from_secs(6), task)
        .await
        .unwrap()
        .unwrap()
}

fn LocalClient(base: &str) -> Client {
    Client::New(
        Config::New("fixture-token")
            .unwrap()
            .WithBaseUrl(base)
            .unwrap()
            .WithTimeout(Duration::from_secs(3))
            .unwrap(),
    )
    .unwrap()
}

fn FixtureFile(name: &str) -> FileData {
    FileData::New(name, vec![0, 0xff, 0x80, 13, 10, 47]).WithMimeType("application/octet-stream")
}

fn ImageReply() -> Reply {
    Reply::New(
        200,
        r#"{"created":1,"data":[{"b64_json":"AQI=","encrypted_edit_state":"fixture-state","revised_prompt":"test"}],"model":"fixture","background":"opaque","output_format":"png","quality":"high","size":"1024x1024","usage":{"input_tokens":3,"input_tokens_details":{"image_tokens":1,"text_tokens":2},"output_tokens":4,"total_tokens":7}}"#,
    )
}

fn MultipartText(record: &Observed, name: &str, value: &str) -> bool {
    String::from_utf8_lossy(&record.body).contains(&format!("name=\"{name}\"\r\n\r\n{value}"))
}

fn MultipartFile(record: &Observed, name: &str, filename: &str) -> bool {
    String::from_utf8_lossy(&record.body)
        .contains(&format!("name=\"{name}\"; filename=\"{filename}\""))
        && record
            .body
            .windows(6)
            .any(|b| b == [0, 255, 128, 13, 10, 47])
}

#[tokio::test]
async fn ImagesGenerateTypedUsageAndExactJson() {
    let (base, server) = StartServer(vec![ImageReply()]).await;
    let mut request = ImageGenerateRequest::New("fixture prompt");
    request.settings.model = Optional::Value("image-fixture".into());
    request.settings.background = Optional::Null;
    request.settings.outputFormat = Optional::Value(ImageOutputFormat::Png);
    request.settings.safetyIdentifier = Optional::Value("fixture-safety".into());
    request.settings.n = Optional::Value(2);
    let response = LocalClient(&base)
        .Images()
        .Generate(&request)
        .await
        .unwrap();
    assert_eq!(
        response.data.unwrap()[0].encryptedEditState.as_deref(),
        Some("fixture-state")
    );
    let usage = response.usage.unwrap();
    assert_eq!(usage.totalTokens, 7);
    assert_eq!(usage.inputTokensDetails.textTokens, 2);
    let records = Observations(server).await;
    assert_eq!(
        records[0].requestLine,
        "POST /v1/images/generations HTTP/1.1"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&records[0].body).unwrap(),
        json!({"prompt":"fixture prompt","model":"image-fixture","background":null,"n":2,"output_format":"png","safety_identifier":"fixture-safety"})
    );
}

#[tokio::test]
async fn ImagesEditReferencesOrAttachmentsAndVariation() {
    let (base, server) = StartServer(vec![ImageReply(), ImageReply(), ImageReply()]).await;
    let client = LocalClient(&base);
    let mut reference = ImageEditRequest::New("fixture refs");
    reference.images = Some(vec![ImageReference {
        fileId: Some("file-fixture".into()),
        imageUrl: None,
    }]);
    reference.previousRequestId = Some("request-fixture".into());
    reference.store = Some(false);
    client.Images().Edit(reference).await.unwrap();
    let mut edit = ImageEditRequest::New("fixture attachments");
    edit.settings.background = Optional::Null;
    edit.images = Some(vec![ImageReference {
        fileId: Some("file-other".into()),
        imageUrl: None,
    }]);
    edit.image = Some(ImageFiles::Multiple(vec![
        FixtureFile("one.bin"),
        FixtureFile("two.bin"),
    ]));
    edit.markup = Some(FixtureFile("markup.bin"));
    edit.mask = Some(FixtureFile("mask.bin"));
    edit.inputFidelity = Optional::Value(ImageInputFidelity::High);
    edit.store = Some(false);
    client.Images().Edit(edit).await.unwrap();
    let mut variation = ImageVariationRequest::New(FixtureFile("variation.bin"));
    variation.size = Optional::Value(ImageVariationSize::Size512X512);
    client.Images().CreateVariation(variation).await.unwrap();
    let records = Observations(server).await;
    assert_eq!(records[0].requestLine, "POST /v1/images/edits HTTP/1.1");
    assert_eq!(
        serde_json::from_slice::<Value>(&records[0].body).unwrap(),
        json!({"prompt":"fixture refs","images":[{"file_id":"file-fixture"}],"previous_request_id":"request-fixture","store":false})
    );
    assert_eq!(records[1].requestLine, "POST /v1/images/edits HTTP/1.1");
    assert!(records[1].headers["content-type"].starts_with("multipart/form-data; boundary="));
    assert!(MultipartFile(&records[1], "image[]", "one.bin"));
    assert!(MultipartFile(&records[1], "image[]", "two.bin"));
    assert!(MultipartFile(&records[1], "markup", "markup.bin"));
    assert!(MultipartFile(&records[1], "mask", "mask.bin"));
    assert!(MultipartText(
        &records[1],
        "images[][file_id]",
        "file-other"
    ));
    assert!(MultipartText(&records[1], "input_fidelity", "high"));
    assert!(MultipartText(&records[1], "store", "false"));
    assert!(!String::from_utf8_lossy(&records[1].body).contains("name=\"background\""));
    assert_eq!(
        records[2].requestLine,
        "POST /v1/images/variations HTTP/1.1"
    );
    assert!(MultipartFile(&records[2], "image", "variation.bin"));
    assert!(MultipartText(&records[2], "size", "512x512"));
}

fn ImageStreamReply(prefix: &str) -> Reply {
    let partial = json!({"type":format!("{prefix}.partial_image"),"b64_json":"AQI=","background":"opaque","created_at":1,
        "output_format":"png","partial_image_index":0,"quality":"high","size":"1024x1024"});
    let complete = json!({"type":format!("{prefix}.completed"),"b64_json":"AQID","background":"opaque","created_at":1,
        "output_format":"png","quality":"high","size":"1024x1024","usage":{"input_tokens":2,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":3}});
    let mut reply = Reply::New(
        200,
        &format!("data: {partial}\r\n\r\ndata: {complete}\n\ndata: [DONE]\n\n"),
    )
    .Header("Content-Type", "text/event-stream");
    reply.fragment = true;
    reply
}

#[tokio::test]
async fn ImageGenerateAndMultipartEditStreamTypedTerminal() {
    let (base, server) = StartServer(vec![
        ImageStreamReply("image_generation"),
        ImageStreamReply("image_edit"),
    ])
    .await;
    let client = LocalClient(&base);
    let mut stream = client
        .Images()
        .GenerateStream(&ImageGenerateRequest::New("fixture"))
        .await
        .unwrap();
    assert!(
        matches!(stream.NextJson::<ImageStreamEvent>().await.unwrap(),Some(ImageStreamEvent::GenerationPartial(item)) if item.partialImageIndex==0)
    );
    assert!(
        matches!(stream.NextJson::<ImageStreamEvent>().await.unwrap(),Some(ImageStreamEvent::GenerationCompleted(item)) if item.usage.totalTokens==3)
    );
    assert!(
        stream
            .NextJson::<ImageStreamEvent>()
            .await
            .unwrap()
            .is_none()
            && stream.IsClosed()
    );
    let mut edit = ImageEditRequest::New("fixture edit");
    edit.image = Some(ImageFiles::Single(FixtureFile("edit.bin")));
    let mut stream = client.Images().EditStream(edit).await.unwrap();
    assert!(matches!(
        stream.NextJson::<ImageStreamEvent>().await.unwrap(),
        Some(ImageStreamEvent::EditPartial(_))
    ));
    assert!(matches!(
        stream.NextJson::<ImageStreamEvent>().await.unwrap(),
        Some(ImageStreamEvent::EditCompleted(_))
    ));
    assert!(
        stream
            .NextJson::<ImageStreamEvent>()
            .await
            .unwrap()
            .is_none()
            && stream.IsClosed()
    );
    let records = Observations(server).await;
    assert_eq!(records[0].headers["accept"], "text/event-stream");
    assert_eq!(
        serde_json::from_slice::<Value>(&records[0].body).unwrap()["stream"],
        true
    );
    assert_eq!(records[1].headers["accept"], "text/event-stream");
    assert!(MultipartText(&records[1], "stream", "true"));
    assert!(MultipartFile(&records[1], "image", "edit.bin"));
}

#[tokio::test]
async fn AudioTranscriptionFormatsAndNestedMultipart() {
    let (base,server)=StartServer(vec![
        Reply::New(200,r#"{"text":"fixture","languages":[{"code":"en"}],"usage":{"type":"tokens","input_tokens":2,"output_tokens":1,"total_tokens":3}}"#),
        Reply::New(200,r#"{"duration":1.5,"language":"en","text":"fixture","words":[{"word":"fixture","start":0.0,"end":1.5}],"usage":{"type":"duration","seconds":1.5}}"#),
        Reply::New(200,r#"{"duration":1.0,"task":"transcribe","text":"fixture","segments":[{"id":"seg","start":0.0,"end":1.0,"speaker":"A","text":"fixture","type":"transcript.text.segment"}]}"#),
        Reply::New(200,"fixture text").Header("Content-Type","text/plain"),
    ]).await;
    let client = LocalClient(&base);
    let mut request = TranscriptionRequest::New("fixture-model", FixtureFile("sample.bin"));
    request.chunkingStrategy = Some(AudioChunking::ServerVad(VadConfig {
        threshold: Some(0.5),
        prefixPaddingMs: Some(100),
        ..VadConfig::default()
    }));
    request.include = Some(vec![TranscriptionInclude::Logprobs]);
    request.knownSpeakerNames = Some(vec!["A".into(), "B".into()]);
    request.knownSpeakerReferences = Some(vec!["ref-a".into(), "ref-b".into()]);
    let result = client
        .Audio()
        .Transcriptions()
        .Create(request)
        .await
        .unwrap();
    assert!(
        matches!(result,TranscriptionResult::Json(value) if value.text=="fixture" && matches!(&value.usage,Some(AudioUsage::Tokens(usage)) if usage.totalTokens==3))
    );
    let mut request = TranscriptionRequest::New("fixture", FixtureFile("sample.bin"));
    request.responseFormat = Some(AudioResponseFormat::VerboseJson);
    let result = client
        .Audio()
        .Transcriptions()
        .Create(request)
        .await
        .unwrap();
    assert!(
        matches!(result,TranscriptionResult::Verbose(value) if value.words.as_ref().is_some_and(|words|words[0].end==1.5))
    );
    let mut request = TranscriptionRequest::New("fixture", FixtureFile("sample.bin"));
    request.responseFormat = Some(AudioResponseFormat::DiarizedJson);
    let result = client
        .Audio()
        .Transcriptions()
        .Create(request)
        .await
        .unwrap();
    assert!(
        matches!(result,TranscriptionResult::Diarized(value) if value.segments[0].speaker=="A")
    );
    let mut request = TranscriptionRequest::New("fixture", FixtureFile("sample.bin"));
    request.responseFormat = Some(AudioResponseFormat::Text);
    assert_eq!(
        client
            .Audio()
            .Transcriptions()
            .Create(request)
            .await
            .unwrap(),
        TranscriptionResult::Text("fixture text".into())
    );
    let records = Observations(server).await;
    assert!(records.iter().all(|record| record.requestLine
        == "POST /v1/audio/transcriptions HTTP/1.1"
        && MultipartFile(record, "file", "sample.bin")));
    assert!(MultipartText(
        &records[0],
        "chunking_strategy[type]",
        "server_vad"
    ));
    assert!(MultipartText(
        &records[0],
        "chunking_strategy[prefix_padding_ms]",
        "100"
    ));
    assert!(MultipartText(
        &records[0],
        "chunking_strategy[threshold]",
        "0.5"
    ));
    assert!(MultipartText(&records[0], "include[]", "logprobs"));
    assert!(MultipartText(&records[0], "known_speaker_names[]", "A"));
    assert!(MultipartText(&records[0], "known_speaker_names[]", "B"));
    assert!(MultipartText(
        &records[0],
        "known_speaker_references[]",
        "ref-a"
    ));
    assert!(MultipartText(
        &records[1],
        "response_format",
        "verbose_json"
    ));
    assert!(MultipartText(
        &records[2],
        "response_format",
        "diarized_json"
    ));
    assert!(MultipartText(&records[3], "response_format", "text"));
}

#[tokio::test]
async fn AudioTranslationsJsonTextVerbose() {
    let (base, server) = StartServer(vec![
        Reply::New(200, r#"{"text":"fixture translation"}"#),
        Reply::New(200, "1\n00:00:00,000 --> 00:00:01,000\nfixture\n")
            .Header("Content-Type", "text/plain"),
        Reply::New(200, r#"{"duration":1.0,"language":"en","text":"fixture"}"#),
    ])
    .await;
    let client = LocalClient(&base);
    let result = client
        .Audio()
        .Translations()
        .Create(TranslationRequest::New(
            "fixture",
            FixtureFile("sample.bin"),
        ))
        .await
        .unwrap();
    assert!(matches!(result,TranslationResult::Json(value) if value.text=="fixture translation"));
    let mut request = TranslationRequest::New("fixture", FixtureFile("sample.bin"));
    request.responseFormat = Some(TranslationFormat::Srt);
    assert!(
        matches!(client.Audio().Translations().Create(request).await.unwrap(),TranslationResult::Text(value) if value.contains("00:00:01,000"))
    );
    let mut request = TranslationRequest::New("fixture", FixtureFile("sample.bin"));
    request.responseFormat = Some(TranslationFormat::VerboseJson);
    assert!(
        matches!(client.Audio().Translations().Create(request).await.unwrap(),TranslationResult::Verbose(value) if value.duration==1.0)
    );
    let records = Observations(server).await;
    assert!(records.iter().all(|record| record.requestLine
        == "POST /v1/audio/translations HTTP/1.1"
        && MultipartFile(record, "file", "sample.bin")));
    assert!(MultipartText(&records[1], "response_format", "srt"));
}

#[tokio::test]
async fn AudioTranscriptionStreamMultipartAndTypedEvents() {
    let sse = concat!(
        "data: {\"type\":\"transcript.text.delta\",\"delta\":\"fixture\",\"segment_id\":\"a\"}\r\n\r\n",
        "data: {\"type\":\"transcript.text.segment\",\"id\":\"a\",\"speaker\":\"A\",\"start\":0,\"end\":1,\"text\":\"fixture\"}\n\n",
        "data: {\"type\":\"transcript.text.done\",\"text\":\"fixture\"}\n\ndata: [DONE]\n\n"
    );
    let mut reply = Reply::New(200, sse).Header("Content-Type", "text/event-stream");
    reply.fragment = true;
    let (base, server) = StartServer(vec![reply]).await;
    let mut stream = LocalClient(&base)
        .Audio()
        .Transcriptions()
        .CreateStream(TranscriptionRequest::New(
            "fixture",
            FixtureFile("sample.bin"),
        ))
        .await
        .unwrap();
    assert!(
        matches!(stream.NextJson::<TranscriptionStreamEvent>().await.unwrap(),Some(TranscriptionStreamEvent::Delta{delta,..}) if delta=="fixture")
    );
    assert!(
        matches!(stream.NextJson::<TranscriptionStreamEvent>().await.unwrap(),Some(TranscriptionStreamEvent::Segment{speaker,..}) if speaker=="A")
    );
    assert!(
        matches!(stream.NextJson::<TranscriptionStreamEvent>().await.unwrap(),Some(TranscriptionStreamEvent::Done{text,..}) if text=="fixture")
    );
    assert!(
        stream
            .NextJson::<TranscriptionStreamEvent>()
            .await
            .unwrap()
            .is_none()
            && stream.IsClosed()
    );
    let records = Observations(server).await;
    assert!(MultipartText(&records[0], "stream", "true"));
    assert!(MultipartFile(&records[0], "file", "sample.bin"));
    assert_eq!(records[0].headers["accept"], "text/event-stream");
}

#[tokio::test]
async fn AudioSpeechBinaryAndSseModeUsesExplicitFormat() {
    let mut first = Reply::New(200, "").Header("Content-Type", "application/octet-stream");
    first.body = vec![0, 255, 1, 128];
    let mut second = Reply::New(200, "").Header("Content-Type", "application/octet-stream");
    second.body = first.body.clone();
    let expected = first.body.clone();
    let third = Reply::New(
        200,
        "data: {\"type\":\"speech.audio.delta\",\"audio\":\"AQI=\"}\n\ndata: [DONE]\n\n",
    )
    .Header("Content-Type", "text/event-stream");
    let (base, server) = StartServer(vec![first, second, third]).await;
    let client = LocalClient(&base);
    let mut request = SpeechRequest::New(
        "fixture",
        "fixture",
        SpeechVoice::Id(VoiceId {
            id: "voice-fixture".into(),
        }),
    );
    request.responseFormat = Some(SpeechResponseFormat::Wav);
    assert_eq!(
        client
            .Audio()
            .Speech()
            .Create(&request)
            .await
            .unwrap()
            .Body(),
        expected
    );
    let mut stream = client.Audio().Speech().Open(&request).await.unwrap();
    let mut all = vec![];
    while let Some(bytes) = stream.Next().await.unwrap() {
        all.extend(bytes);
    }
    assert_eq!(all, expected);
    let mut events = client.Audio().Speech().OpenEvents(&request).await.unwrap();
    let event: Value = events.NextJson().await.unwrap().unwrap();
    assert_eq!(event["audio"], "AQI=");
    assert!(events.NextJson::<Value>().await.unwrap().is_none());
    let records = Observations(server).await;
    for record in &records[..2] {
        assert_eq!(record.headers["accept"], "application/octet-stream");
        assert_eq!(
            serde_json::from_slice::<Value>(&record.body).unwrap(),
            json!({"model":"fixture","input":"fixture","voice":{"id":"voice-fixture"},"response_format":"wav"})
        );
    }
    assert_eq!(records[2].headers["accept"], "text/event-stream");
    assert_eq!(
        serde_json::from_slice::<Value>(&records[2].body).unwrap()["stream_format"],
        "sse"
    );
}

#[tokio::test]
async fn VoicesMultipartSamplePromptDelete() {
    let sample = Reply::New(
        200,
        r#"{"id":"voice-a","created_at":1,"name":"fixture","object":"audio.voice","type":"audio_sample"}"#,
    );
    let prompt = Reply::New(
        200,
        r#"{"id":"voice-b","created_at":2,"name":"fixture","object":"audio.voice","type":"prompt","prompt":"fixture description"}"#,
    );
    let deleted = Reply::New(
        200,
        r#"{"id":"voice-b","deleted":true,"object":"audio.voice.deleted"}"#,
    );
    let (base, server) = StartServer(vec![sample, prompt, deleted]).await;
    let client = LocalClient(&base);
    let value = client
        .Audio()
        .Voices()
        .Create(VoiceCreateRequest::AudioSample {
            audioSample: FixtureFile("sample.bin"),
            consent: "consent-fixture".into(),
            name: "fixture".into(),
            includeType: false,
        })
        .await
        .unwrap();
    assert_eq!(value.kind, VoiceType::AudioSample);
    let value = client
        .Audio()
        .Voices()
        .Create(VoiceCreateRequest::Prompt {
            name: "fixture".into(),
            prompt: "fixture description".into(),
            model: Some("fixture-model".into()),
            scriptHint: Some("fixture-script".into()),
        })
        .await
        .unwrap();
    assert_eq!(value.kind, VoiceType::Prompt);
    assert!(
        client
            .Audio()
            .Voices()
            .Delete("voice-b")
            .await
            .unwrap()
            .deleted
    );
    let records = Observations(server).await;
    assert!(MultipartFile(&records[0], "audio_sample", "sample.bin"));
    assert!(MultipartText(&records[0], "consent", "consent-fixture"));
    assert!(!String::from_utf8_lossy(&records[0].body).contains("name=\"type\""));
    assert!(MultipartText(&records[1], "type", "prompt"));
    assert!(MultipartText(&records[1], "prompt", "fixture description"));
    assert!(MultipartText(&records[1], "model", "fixture-model"));
    assert!(MultipartText(&records[1], "script_hint", "fixture-script"));
    assert_eq!(
        records[2].requestLine,
        "DELETE /v1/audio/voices/voice-b HTTP/1.1"
    );
}

#[tokio::test]
async fn VoiceConsentCreateRetrieveUpdateListDelete() {
    let value = json!({"id":"consent/a","created_at":1,"language":"en","name":"fixture-name","object":"audio.voice_consent"});
    let updated = json!({"id":"consent/a","created_at":1,"language":"en","name":"updated","object":"audio.voice_consent"});
    let (base, server) = StartServer(vec![
        Reply::New(200, &value.to_string()),
        Reply::New(200, &value.to_string()),
        Reply::New(200, &updated.to_string()),
        Reply::New(200, &json!({"data":[updated],"has_more":true}).to_string()),
        Reply::New(
            200,
            r#"{"id":"consent/a","deleted":true,"object":"audio.voice_consent"}"#,
        ),
    ])
    .await;
    let client = LocalClient(&base);
    let consent = client
        .Audio()
        .VoiceConsents()
        .Create(VoiceConsentCreateRequest {
            language: "en".into(),
            name: "fixture-name".into(),
            recording: FixtureFile("consent.bin"),
        })
        .await
        .unwrap();
    assert_eq!(consent.id, "consent/a");
    assert_eq!(
        client
            .Audio()
            .VoiceConsents()
            .Retrieve(&consent.id)
            .await
            .unwrap()
            .language,
        "en"
    );
    assert_eq!(
        client
            .Audio()
            .VoiceConsents()
            .Update(&consent.id, "updated")
            .await
            .unwrap()
            .name,
        "updated"
    );
    let page = client
        .Audio()
        .VoiceConsents()
        .List(&VoiceConsentListQuery {
            after: Some("after/a".into()),
            limit: Some(5),
        })
        .await
        .unwrap();
    assert_eq!(page.NextAfter().unwrap(), Some("consent/a"));
    assert!(
        client
            .Audio()
            .VoiceConsents()
            .Delete(&consent.id)
            .await
            .unwrap()
            .deleted
    );
    let records = Observations(server).await;
    assert!(MultipartText(&records[0], "language", "en"));
    assert!(MultipartFile(&records[0], "recording", "consent.bin"));
    assert_eq!(
        records[1].requestLine,
        "GET /v1/audio/voice_consents/consent%2Fa HTTP/1.1"
    );
    assert_eq!(
        records[2].requestLine,
        "POST /v1/audio/voice_consents/consent%2Fa HTTP/1.1"
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&records[2].body).unwrap(),
        json!({"name":"updated"})
    );
    assert_eq!(
        records[3].requestLine,
        "GET /v1/audio/voice_consents?after=after%2Fa&limit=5 HTTP/1.1"
    );
    assert_eq!(
        records[4].requestLine,
        "DELETE /v1/audio/voice_consents/consent%2Fa HTTP/1.1"
    );
}

#[tokio::test]
async fn MediaInvalidInputsNeverDispatch() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}/v1", listener.local_addr().unwrap());
    let client = LocalClient(&base);
    assert!(matches!(
        client
            .Images()
            .Generate(&ImageGenerateRequest::New(" "))
            .await,
        Err(Error::InvalidRequest(_))
    ));
    let mut edit = ImageEditRequest::New("fixture");
    edit.image = Some(ImageFiles::Multiple(vec![]));
    assert!(matches!(
        client.Images().Edit(edit).await,
        Err(Error::InvalidRequest(_))
    ));
    let mut request = TranscriptionRequest::New("fixture", FixtureFile("sample.bin"));
    request.temperature = Some(f64::NAN);
    assert!(matches!(
        client.Audio().Transcriptions().Create(request).await,
        Err(Error::InvalidRequest(_))
    ));
    let mut request = SpeechRequest::New("fixture", "fixture", "voice");
    request.speed = Some(10.0);
    assert!(matches!(
        client.Audio().Speech().Create(&request).await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .Audio()
            .Voices()
            .Create(VoiceCreateRequest::AudioSample {
                audioSample: FixtureFile("sample.bin"),
                consent: "".into(),
                name: "voice".into(),
                includeType: false
            })
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(
        timeout(Duration::from_millis(40), listener.accept())
            .await
            .is_err()
    );
}
