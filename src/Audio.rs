use crate::Files::FileData;
use crate::MediaFormsModule::{AddMediaFile, MediaForm};
use crate::Models::{BorrowPairs, CursorPage, Identified};
use crate::{
    BinaryStream, Client, EncodeSegment, Error, MultipartBody, NonStreamingFlag, RawResponse,
    RequestOptions, SseStream,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AudioResponseFormat {
    #[serde(rename = "json")]
    Json,
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "srt")]
    Srt,
    #[serde(rename = "verbose_json")]
    VerboseJson,
    #[serde(rename = "vtt")]
    Vtt,
    #[serde(rename = "diarized_json")]
    DiarizedJson,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranslationFormat {
    #[serde(rename = "json")]
    Json,
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "srt")]
    Srt,
    #[serde(rename = "verbose_json")]
    VerboseJson,
    #[serde(rename = "vtt")]
    Vtt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeechResponseFormat {
    #[serde(rename = "mp3")]
    Mp3,
    #[serde(rename = "opus")]
    Opus,
    #[serde(rename = "aac")]
    Aac,
    #[serde(rename = "flac")]
    Flac,
    #[serde(rename = "wav")]
    Wav,
    #[serde(rename = "pcm")]
    Pcm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpeechStreamFormat {
    #[serde(rename = "sse")]
    Sse,
    #[serde(rename = "audio")]
    Audio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranscriptionInclude {
    #[serde(rename = "logprobs")]
    Logprobs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimestampGranularity {
    #[serde(rename = "word")]
    Word,
    #[serde(rename = "segment")]
    Segment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChunkingAuto {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VadKind {
    #[serde(rename = "server_vad")]
    ServerVad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoiceType {
    #[serde(rename = "audio_sample")]
    AudioSample,
    #[serde(rename = "prompt")]
    Prompt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranscriptSegmentKind {
    #[serde(rename = "transcript.text.segment")]
    TranscriptTextSegment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranscriptTask {
    #[serde(rename = "transcribe")]
    Transcribe,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VadConfig {
    #[serde(rename = "type")]
    pub kind: VadKind,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "prefix_padding_ms"
    )]
    pub prefixPaddingMs: Option<u64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "silence_duration_ms"
    )]
    pub silenceDurationMs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub threshold: Option<f64>,
}

impl Default for VadConfig {
    fn default() -> Self {
        Self {
            kind: VadKind::ServerVad,
            prefixPaddingMs: None,
            silenceDurationMs: None,
            threshold: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AudioChunking {
    Auto(ChunkingAuto),
    ServerVad(VadConfig),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TranscriptionRequest {
    #[serde(skip)]
    pub file: FileData,
    pub model: String,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "chunking_strategy"
    )]
    pub chunkingStrategy: Option<AudioChunking>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<TranscriptionInclude>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keywords: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "known_speaker_names"
    )]
    pub knownSpeakerNames: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "known_speaker_references"
    )]
    pub knownSpeakerReferences: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "response_format"
    )]
    pub responseFormat: Option<AudioResponseFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "timestamp_granularities"
    )]
    pub timestampGranularities: Option<Vec<TimestampGranularity>>,
}

fn CheckAudioModel(model: &str, temperature: Option<f64>) -> Result<(), Error> {
    if model.trim().is_empty()
        || temperature.is_some_and(|value| !value.is_finite() || !(0.0..=1.0).contains(&value))
    {
        return Err(Error::InvalidRequest(
            "Invalid audio model or temperature".into(),
        ));
    }
    Ok(())
}

impl TranscriptionRequest {
    pub fn New(model: impl Into<String>, file: FileData) -> Self {
        Self {
            file,
            model: model.into(),
            chunkingStrategy: None,
            include: None,
            keywords: None,
            knownSpeakerNames: None,
            knownSpeakerReferences: None,
            language: None,
            languages: None,
            prompt: None,
            responseFormat: None,
            temperature: None,
            timestampGranularities: None,
        }
    }

    fn Multipart(self, stream: bool) -> Result<MultipartBody, Error> {
        self.MultipartFlag(stream.then_some(true))
    }
    fn MultipartFlag(self, stream: Option<bool>) -> Result<MultipartBody, Error> {
        CheckAudioModel(&self.model, self.temperature)?;
        if let Some(AudioChunking::ServerVad(vad)) = &self.chunkingStrategy
            && vad
                .threshold
                .is_some_and(|value| !value.is_finite() || !(0.0..=1.0).contains(&value))
        {
            return Err(Error::InvalidRequest("Invalid audio VAD threshold".into()));
        }
        let mut fields = serde_json::to_value(&self)?;
        if let Some(stream) = stream {
            fields
                .as_object_mut()
                .ok_or_else(|| Error::InvalidRequest("Expected transcription object".into()))?
                .insert("stream".into(), Value::Bool(stream));
        }
        AddMediaFile(MediaForm(&fields)?, "file", self.file)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TranslationRequest {
    #[serde(skip)]
    pub file: FileData,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "response_format"
    )]
    pub responseFormat: Option<TranslationFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
}
impl TranslationRequest {
    pub fn New(model: impl Into<String>, file: FileData) -> Self {
        Self {
            file,
            model: model.into(),
            prompt: None,
            responseFormat: None,
            temperature: None,
        }
    }
    fn Multipart(self) -> Result<MultipartBody, Error> {
        CheckAudioModel(&self.model, self.temperature)?;
        AddMediaFile(MediaForm(&serde_json::to_value(&self)?)?, "file", self.file)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioLanguage {
    pub code: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioLogprob {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<Vec<f64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logprob: Option<f64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioStreamLogprob {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logprob: Option<f64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioInputTokenDetails {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "audio_tokens"
    )]
    pub audioTokens: Option<u64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "text_tokens"
    )]
    pub textTokens: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioTokenUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: u64,
    #[serde(rename = "output_tokens")]
    pub outputTokens: u64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: u64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "input_token_details"
    )]
    pub inputTokenDetails: Option<AudioInputTokenDetails>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum AudioUsage {
    #[serde(rename = "tokens")]
    Tokens(AudioTokenUsage),
    #[serde(rename = "duration")]
    Duration { seconds: f64 },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transcription {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub languages: Option<Vec<AudioLanguage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logprobs: Option<Vec<AudioLogprob>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<AudioUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptionSegment {
    pub id: i64,
    #[serde(rename = "avg_logprob")]
    pub avgLogprob: f64,
    #[serde(rename = "compression_ratio")]
    pub compressionRatio: f64,
    pub end: f64,
    #[serde(rename = "no_speech_prob")]
    pub noSpeechProb: f64,
    pub seek: i64,
    pub start: f64,
    pub temperature: f64,
    pub text: String,
    pub tokens: Vec<i64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptionWord {
    pub end: f64,
    pub start: f64,
    pub word: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptionVerbose {
    pub duration: f64,
    pub language: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<TranscriptionSegment>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<AudioUsage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub words: Option<Vec<TranscriptionWord>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DiarizedSegment {
    pub id: String,
    pub end: f64,
    pub speaker: String,
    pub start: f64,
    pub text: String,
    #[serde(rename = "type")]
    pub kind: TranscriptSegmentKind,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranscriptionDiarized {
    pub duration: f64,
    pub segments: Vec<DiarizedSegment>,
    pub task: TranscriptTask,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<AudioUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum TranscriptionResult {
    Json(Transcription),
    Verbose(TranscriptionVerbose),
    Diarized(TranscriptionDiarized),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum TranscriptionStreamEvent {
    #[serde(rename = "transcript.text.delta")]
    Delta {
        delta: String,
        #[serde(default)]
        logprobs: Option<Vec<AudioStreamLogprob>>,
        #[serde(rename = "segment_id", default)]
        segmentId: Option<String>,
    },
    #[serde(rename = "transcript.text.done")]
    Done {
        text: String,
        #[serde(default)]
        languages: Option<Vec<AudioLanguage>>,
        #[serde(default)]
        logprobs: Option<Vec<AudioStreamLogprob>>,
        #[serde(default)]
        usage: Option<AudioUsage>,
    },
    #[serde(rename = "transcript.text.segment")]
    Segment {
        id: String,
        end: f64,
        speaker: String,
        start: f64,
        text: String,
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Translation {
    pub text: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TranslationVerbose {
    pub duration: f64,
    pub language: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<TranscriptionSegment>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum TranslationResult {
    Json(Translation),
    Verbose(TranslationVerbose),
    Text(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VoiceId {
    pub id: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SpeechVoice {
    Name(String),
    Id(VoiceId),
}
impl From<&str> for SpeechVoice {
    fn from(value: &str) -> Self {
        Self::Name(value.into())
    }
}
impl From<String> for SpeechVoice {
    fn from(value: String) -> Self {
        Self::Name(value)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpeechRequest {
    pub input: String,
    pub model: String,
    pub voice: SpeechVoice,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "response_format"
    )]
    pub responseFormat: Option<SpeechResponseFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "stream_format"
    )]
    pub streamFormat: Option<SpeechStreamFormat>,
}
impl SpeechRequest {
    pub fn New(
        model: impl Into<String>,
        input: impl Into<String>,
        voice: impl Into<SpeechVoice>,
    ) -> Self {
        Self {
            input: input.into(),
            model: model.into(),
            voice: voice.into(),
            instructions: None,
            responseFormat: None,
            speed: None,
            streamFormat: None,
        }
    }
    fn Body(&self) -> Result<Value, Error> {
        let voice = match &self.voice {
            SpeechVoice::Name(value) => value,
            SpeechVoice::Id(value) => &value.id,
        };
        if self.model.trim().is_empty()
            || self.input.trim().is_empty()
            || voice.trim().is_empty()
            || self
                .speed
                .is_some_and(|v| !v.is_finite() || !(0.25..=4.0).contains(&v))
        {
            return Err(Error::InvalidRequest(
                "Invalid speech model, input, voice or speed".into(),
            ));
        }
        Ok(serde_json::to_value(self)?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiceCreateRequest {
    AudioSample {
        audioSample: FileData,
        consent: String,
        name: String,
        includeType: bool,
    },
    Prompt {
        name: String,
        prompt: String,
        model: Option<String>,
        scriptHint: Option<String>,
    },
}
impl VoiceCreateRequest {
    fn Multipart(self) -> Result<MultipartBody, Error> {
        match self {
            Self::AudioSample {
                audioSample,
                consent,
                name,
                includeType,
            } => {
                if consent.trim().is_empty() || name.trim().is_empty() {
                    return Err(Error::InvalidRequest(
                        "Voice consent and name are required".into(),
                    ));
                }
                let mut form = MultipartBody::New()
                    .WithText("consent", &consent)?
                    .WithText("name", &name)?;
                if includeType {
                    form = form.WithText("type", "audio_sample")?;
                }
                AddMediaFile(form, "audio_sample", audioSample)
            }
            Self::Prompt {
                name,
                prompt,
                model,
                scriptHint,
            } => {
                if name.trim().is_empty() || prompt.trim().is_empty() {
                    return Err(Error::InvalidRequest(
                        "Voice name and prompt are required".into(),
                    ));
                }
                let mut form = MultipartBody::New()
                    .WithText("name", &name)?
                    .WithText("prompt", &prompt)?
                    .WithText("type", "prompt")?;
                if let Some(model) = model {
                    form = form.WithText("model", &model)?;
                }
                if let Some(script) = scriptHint {
                    form = form.WithText("script_hint", &script)?;
                }
                Ok(form)
            }
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub name: String,
    pub object: String,
    #[serde(rename = "type")]
    pub kind: VoiceType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: String,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceConsentCreateRequest {
    pub language: String,
    pub name: String,
    pub recording: FileData,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VoiceConsent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub language: String,
    pub name: String,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
impl Identified for VoiceConsent {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoiceConsentDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: String,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VoiceConsentListQuery {
    pub after: Option<String>,
    pub limit: Option<u32>,
}

pub struct AudioResource<'a> {
    client: &'a Client,
}
pub struct TranscriptionsResource<'a> {
    client: &'a Client,
}
pub struct TranslationsResource<'a> {
    client: &'a Client,
}
pub struct SpeechResource<'a> {
    client: &'a Client,
}
pub struct VoicesResource<'a> {
    client: &'a Client,
}
pub struct VoiceConsentsResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Audio(&self) -> AudioResource<'_> {
        AudioResource { client: self }
    }
}
impl<'a> AudioResource<'a> {
    pub fn Transcriptions(&self) -> TranscriptionsResource<'a> {
        TranscriptionsResource {
            client: self.client,
        }
    }
    pub fn Translations(&self) -> TranslationsResource<'a> {
        TranslationsResource {
            client: self.client,
        }
    }
    pub fn Speech(&self) -> SpeechResource<'a> {
        SpeechResource {
            client: self.client,
        }
    }
    pub fn Voices(&self) -> VoicesResource<'a> {
        VoicesResource {
            client: self.client,
        }
    }
    pub fn VoiceConsents(&self) -> VoiceConsentsResource<'a> {
        VoiceConsentsResource {
            client: self.client,
        }
    }
}

impl TranscriptionsResource<'_> {
    pub async fn CreateRaw(
        &self,
        request: TranscriptionRequest,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.CreateRawWithFlag(request, NonStreamingFlag::Omitted, options)
            .await
    }
    pub async fn CreateRawWithFlag(
        &self,
        request: TranscriptionRequest,
        flag: NonStreamingFlag,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        let form = request.MultipartFlag(flag.WireValue())?;
        self.client
            .RequestMultipartRawWithOptions(
                Method::POST,
                "audio/transcriptions",
                &[],
                &form,
                options,
            )
            .await
    }
    pub async fn Create(
        &self,
        request: TranscriptionRequest,
    ) -> Result<TranscriptionResult, Error> {
        self.CreateWithFlag(request, NonStreamingFlag::Omitted)
            .await
    }
    pub async fn CreateWithFlag(
        &self,
        request: TranscriptionRequest,
        flag: NonStreamingFlag,
    ) -> Result<TranscriptionResult, Error> {
        let format = request.responseFormat.unwrap_or(AudioResponseFormat::Json);
        let form = request.MultipartFlag(flag.WireValue())?;
        self.client
            .RequestMultipartTransform(
                Method::POST,
                "audio/transcriptions",
                &[],
                &form,
                &RequestOptions::default(),
                |raw| match format {
                    AudioResponseFormat::Json => Ok(TranscriptionResult::Json(raw.Parse()?)),
                    AudioResponseFormat::VerboseJson => {
                        Ok(TranscriptionResult::Verbose(raw.Parse()?))
                    }
                    AudioResponseFormat::DiarizedJson => {
                        Ok(TranscriptionResult::Diarized(raw.Parse()?))
                    }
                    AudioResponseFormat::Text
                    | AudioResponseFormat::Srt
                    | AudioResponseFormat::Vtt => Ok(TranscriptionResult::Text(
                        String::from_utf8_lossy(raw.Body()).into_owned(),
                    )),
                },
            )
            .await
    }
    pub async fn OpenCreate(
        &self,
        request: TranscriptionRequest,
        flag: NonStreamingFlag,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        let form = request.MultipartFlag(flag.WireValue())?;
        self.client
            .OpenMultipartRawWithOptions(Method::POST, "audio/transcriptions", &[], &form, options)
            .await
    }
    pub async fn CreateStream(&self, request: TranscriptionRequest) -> Result<SseStream, Error> {
        let form = request.Multipart(true)?;
        self.client
            .OpenMultipart(Method::POST, "audio/transcriptions", &[], &form)
            .await
    }
}
impl TranslationsResource<'_> {
    pub async fn CreateRaw(
        &self,
        request: TranslationRequest,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.client
            .ReportDeprecation("client.audio.translations.create");
        let form = request.Multipart()?;
        self.client
            .RequestMultipartRawWithOptions(Method::POST, "audio/translations", &[], &form, options)
            .await
    }
    pub async fn OpenCreate(
        &self,
        request: TranslationRequest,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        self.client
            .ReportDeprecation("client.audio.translations.create");
        let form = request.Multipart()?;
        self.client
            .OpenMultipartRawWithOptions(Method::POST, "audio/translations", &[], &form, options)
            .await
    }
    pub async fn Create(&self, request: TranslationRequest) -> Result<TranslationResult, Error> {
        let format = request.responseFormat.unwrap_or(TranslationFormat::Json);
        self.client
            .ReportDeprecation("client.audio.translations.create");
        let form = request.Multipart()?;
        self.client
            .RequestMultipartTransform(
                Method::POST,
                "audio/translations",
                &[],
                &form,
                &RequestOptions::default(),
                |raw| match format {
                    TranslationFormat::Json => Ok(TranslationResult::Json(raw.Parse()?)),
                    TranslationFormat::VerboseJson => Ok(TranslationResult::Verbose(raw.Parse()?)),
                    TranslationFormat::Text | TranslationFormat::Srt | TranslationFormat::Vtt => {
                        Ok(TranslationResult::Text(
                            String::from_utf8_lossy(raw.Body()).into_owned(),
                        ))
                    }
                },
            )
            .await
    }
}
impl SpeechResource<'_> {
    pub async fn Create(&self, request: &SpeechRequest) -> Result<RawResponse, Error> {
        let body = request.Body()?;
        self.client
            .RequestOctetStream(Method::POST, "audio/speech", &[], Some(&body))
            .await
    }
    pub async fn Open(&self, request: &SpeechRequest) -> Result<BinaryStream, Error> {
        let body = request.Body()?;
        self.client
            .OpenOctetStream(Method::POST, "audio/speech", &[], Some(&body))
            .await
    }
    pub async fn OpenEvents(&self, request: &SpeechRequest) -> Result<SseStream, Error> {
        let mut request = request.clone();
        request.streamFormat = Some(SpeechStreamFormat::Sse);
        let body = request.Body()?;
        self.client
            .Open(Method::POST, "audio/speech", &[], Some(&body))
            .await
    }
}
impl VoicesResource<'_> {
    pub async fn CreateRaw(
        &self,
        request: VoiceCreateRequest,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        let form = request.Multipart()?;
        self.client
            .RequestMultipartRawWithOptions(Method::POST, "audio/voices", &[], &form, options)
            .await
    }
    pub async fn OpenCreate(
        &self,
        request: VoiceCreateRequest,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        let form = request.Multipart()?;
        self.client
            .OpenMultipartRawWithOptions(Method::POST, "audio/voices", &[], &form, options)
            .await
    }
    pub async fn Create(&self, request: VoiceCreateRequest) -> Result<Voice, Error> {
        let form = request.Multipart()?;
        self.client
            .RequestMultipart(Method::POST, "audio/voices", &[], &form)
            .await
    }
    pub async fn Delete(&self, id: &str) -> Result<VoiceDeleted, Error> {
        let path = format!("audio/voices/{}", EncodeSegment(id)?);
        self.client.Request(Method::DELETE, &path, &[], None).await
    }
}
impl VoiceConsentsResource<'_> {
    fn ConsentForm(request: VoiceConsentCreateRequest) -> Result<MultipartBody, Error> {
        if request.language.trim().is_empty() || request.name.trim().is_empty() {
            return Err(Error::InvalidRequest(
                "Voice consent language and name are required".into(),
            ));
        }
        let form = MultipartBody::New()
            .WithText("language", &request.language)?
            .WithText("name", &request.name)?;
        AddMediaFile(form, "recording", request.recording)
    }
    pub async fn CreateRaw(
        &self,
        request: VoiceConsentCreateRequest,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        let form = Self::ConsentForm(request)?;
        self.client
            .RequestMultipartRawWithOptions(
                Method::POST,
                "audio/voice_consents",
                &[],
                &form,
                options,
            )
            .await
    }
    pub async fn OpenCreate(
        &self,
        request: VoiceConsentCreateRequest,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        let form = Self::ConsentForm(request)?;
        self.client
            .OpenMultipartRawWithOptions(Method::POST, "audio/voice_consents", &[], &form, options)
            .await
    }
    pub async fn Create(&self, request: VoiceConsentCreateRequest) -> Result<VoiceConsent, Error> {
        let form = Self::ConsentForm(request)?;
        self.client
            .RequestMultipart(Method::POST, "audio/voice_consents", &[], &form)
            .await
    }
    pub async fn Retrieve(&self, id: &str) -> Result<VoiceConsent, Error> {
        self.client
            .Request(
                Method::GET,
                &format!("audio/voice_consents/{}", EncodeSegment(id)?),
                &[],
                None,
            )
            .await
    }
    pub async fn Update(&self, id: &str, name: &str) -> Result<VoiceConsent, Error> {
        if name.trim().is_empty() {
            return Err(Error::InvalidRequest(
                "Voice consent name is required".into(),
            ));
        }
        self.client
            .Request(
                Method::POST,
                &format!("audio/voice_consents/{}", EncodeSegment(id)?),
                &[],
                Some(&serde_json::json!({"name":name})),
            )
            .await
    }
    pub async fn List(
        &self,
        query: &VoiceConsentListQuery,
    ) -> Result<CursorPage<VoiceConsent>, Error> {
        let mut pairs: Vec<(String, String)> = vec![];
        if let Some(after) = &query.after {
            pairs.push(("after".into(), after.clone()));
        }
        if let Some(limit) = query.limit {
            pairs.push(("limit".into(), limit.to_string()));
        }
        self.client
            .Request(
                Method::GET,
                "audio/voice_consents",
                &BorrowPairs(&pairs),
                None,
            )
            .await
    }
    pub async fn Delete(&self, id: &str) -> Result<VoiceConsentDeleted, Error> {
        self.client
            .Request(
                Method::DELETE,
                &format!("audio/voice_consents/{}", EncodeSegment(id)?),
                &[],
                None,
            )
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn AudioWireNestedConfigAndVoiceId() -> Result<(), Error> {
        let mut request = TranscriptionRequest::New("fixture", FileData::New("data.bin", vec![1]));
        request.chunkingStrategy = Some(AudioChunking::ServerVad(VadConfig {
            threshold: Some(0.5),
            prefixPaddingMs: Some(100),
            ..VadConfig::default()
        }));
        request.include = Some(vec![TranscriptionInclude::Logprobs]);
        let value = serde_json::to_value(&request)?;
        assert_eq!(
            value,
            json!({"model":"fixture","chunking_strategy":{"type":"server_vad","prefix_padding_ms":100,"threshold":0.5},"include":["logprobs"]})
        );
        let mut speech = SpeechRequest::New(
            "voice-model",
            "fixture",
            SpeechVoice::Id(VoiceId {
                id: "voice-1".into(),
            }),
        );
        speech.responseFormat = Some(SpeechResponseFormat::Wav);
        assert_eq!(
            speech.Body()?,
            json!({"model":"voice-model","input":"fixture","voice":{"id":"voice-1"},"response_format":"wav"})
        );
        Ok(())
    }
    #[test]
    fn TypedTranscriptionEventsAndUsage() -> Result<(), Error> {
        let value: Transcription = serde_json::from_value(
            json!({"text":"fixture","languages":[{"code":"en"}],"usage":{"type":"tokens","input_tokens":2,"output_tokens":1,"total_tokens":3,"input_token_details":{"audio_tokens":2}}}),
        )?;
        assert!(matches!(value.usage,Some(AudioUsage::Tokens(u)) if u.totalTokens==3));
        let event: TranscriptionStreamEvent = serde_json::from_value(
            json!({"type":"transcript.text.segment","id":"s","text":"fixture","speaker":"A","start":0.0,"end":1.0}),
        )?;
        assert!(matches!(event,TranscriptionStreamEvent::Segment{speaker,..} if speaker=="A"));
        Ok(())
    }
}
