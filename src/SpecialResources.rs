//! Explicit special transport resources for the pinned API index.
use crate::ExtraResources::*;
use crate::Files::FileData;
use crate::IndexedRequestModule::{IndexedRoute, PrepareIndexed};
use crate::MediaFormsModule::{AddMediaFile, MediaForm};
use crate::Models::Optional;
use crate::{
    BinaryStream, Client, Error, IndexedRequest, MultipartBody, RawResponse, RequestOptions,
    SseStream,
};
use reqwest::Method;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fmt, marker::PhantomData};

fn Path(template: &str, args: &[(&str, &str)]) -> Result<String, Error> {
    Ok(PrepareIndexed::<Value>(
        IndexedRoute {
            method: Method::POST,
            path: template,
            pathArgs: args,
            fixedQuery: &[],
            bodyKeys: &[],
            queryKeys: &[],
            betaKey: None,
        },
        json!({}),
    )?
    .Path()
    .to_owned())
}

#[derive(Clone, Debug)]
pub struct BinaryRequest(IndexedRequest<Value>);
impl BinaryRequest {
    pub fn OperationNotice(&self) -> Option<crate::Deprecation::DeprecationNotice> {
        self.0.OperationNotice()
    }
    pub fn WithOptions(self, options: RequestOptions) -> Self {
        Self(self.0.WithOptions(options))
    }
    pub fn Path(&self) -> &str {
        self.0.Path()
    }
    pub fn Query(&self) -> &[(String, String)] {
        self.0.Query()
    }
    pub async fn SendRaw(&self, client: &Client) -> Result<RawResponse, Error> {
        self.0.SendRaw(client).await
    }
    pub async fn OpenRaw(&self, client: &Client) -> Result<BinaryStream, Error> {
        self.0.OpenRaw(client).await
    }
}
fn Binary(
    template: &str,
    args: &[(&str, &str)],
    query: &[&str],
    params: Value,
    accept: &'static str,
    beta: Option<&str>,
) -> Result<BinaryRequest, Error> {
    let plan = PrepareIndexed(
        IndexedRoute {
            method: Method::GET,
            path: template,
            pathArgs: args,
            fixedQuery: &[],
            bodyKeys: &[],
            queryKeys: query,
            betaKey: None,
        },
        params,
    )?
    .FixedAccept(accept);
    Ok(BinaryRequest(if let Some(beta) = beta {
        plan.FixedBeta(beta)
    } else {
        plan
    }))
}

fn DeprecatedBinary(
    client: &Client,
    operation: &str,
    build: impl FnOnce() -> Result<BinaryRequest, Error>,
) -> Result<BinaryRequest, Error> {
    client
        .PrepareDeprecated(operation, || build().map(|request| request.0))
        .map(BinaryRequest)
}

impl GenBetaAgentsSessionsArtifactsResource<'_> {
    pub fn PrepareContent(
        &self,
        sessionId: &str,
        artifactId: &str,
    ) -> Result<BinaryRequest, Error> {
        Binary(
            "/agents/sessions/{session_id}/artifacts/{artifact_id}/content",
            &[("session_id", sessionId), ("artifact_id", artifactId)],
            &[],
            json!({}),
            "application/octet-stream",
            Some("agents=v1"),
        )
    }
    pub async fn Content(&self, sessionId: &str, artifactId: &str) -> Result<RawResponse, Error> {
        self.PrepareContent(sessionId, artifactId)?
            .SendRaw(self.client)
            .await
    }
    pub async fn OpenContent(
        &self,
        sessionId: &str,
        artifactId: &str,
    ) -> Result<BinaryStream, Error> {
        self.PrepareContent(sessionId, artifactId)?
            .OpenRaw(self.client)
            .await
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AgentSessionEventStreamRequest {
    #[serde(
        rename = "include_obfuscation",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub includeObfuscation: Option<bool>,
}
#[derive(Clone, Debug)]
pub struct EventRequest(IndexedRequest<Value>);
impl EventRequest {
    pub fn WithOptions(self, options: RequestOptions) -> Self {
        Self(self.0.WithOptions(options))
    }
    pub async fn OpenEvents(&self, client: &Client) -> Result<SseStream, Error> {
        self.0.OpenEvents(client).await
    }
}
impl GenBetaAgentsSessionsEventsResource<'_> {
    pub fn PrepareStream(
        &self,
        sessionId: &str,
        request: &AgentSessionEventStreamRequest,
    ) -> Result<EventRequest, Error> {
        Ok(EventRequest(
            PrepareIndexed(
                IndexedRoute {
                    method: Method::GET,
                    path: "/agents/sessions/{session_id}/events",
                    pathArgs: &[("session_id", sessionId)],
                    fixedQuery: &[],
                    bodyKeys: &[],
                    queryKeys: &["include_obfuscation"],
                    betaKey: None,
                },
                serde_json::to_value(request)?,
            )?
            .FixedBeta("agents=v1"),
        ))
    }
    pub async fn Stream(
        &self,
        sessionId: &str,
        request: &AgentSessionEventStreamRequest,
    ) -> Result<SseStream, Error> {
        self.PrepareStream(sessionId, request)?
            .OpenEvents(self.client)
            .await
    }
}

pub struct ContainersFileContentResource<'a> {
    client: &'a Client,
}
impl<'a> GenContainersFilesResource<'a> {
    pub fn Content(&self) -> ContainersFileContentResource<'a> {
        ContainersFileContentResource {
            client: self.client,
        }
    }
}
impl ContainersFileContentResource<'_> {
    pub fn PrepareRetrieve(&self, containerId: &str, fileId: &str) -> Result<BinaryRequest, Error> {
        Binary(
            "/containers/{container_id}/files/{file_id}/content",
            &[("container_id", containerId), ("file_id", fileId)],
            &[],
            json!({}),
            "application/binary",
            None,
        )
    }
    pub async fn Retrieve(&self, containerId: &str, fileId: &str) -> Result<RawResponse, Error> {
        self.PrepareRetrieve(containerId, fileId)?
            .SendRaw(self.client)
            .await
    }
    pub async fn OpenRetrieve(
        &self,
        containerId: &str,
        fileId: &str,
    ) -> Result<BinaryStream, Error> {
        self.PrepareRetrieve(containerId, fileId)?
            .OpenRaw(self.client)
            .await
    }
}
impl GenLiveSessionsResource<'_> {
    pub fn PrepareDownloadRecording(&self, sessionId: &str) -> Result<BinaryRequest, Error> {
        Binary(
            "/live/sessions/{session_id}/content",
            &[("session_id", sessionId)],
            &[],
            json!({}),
            "application/binary",
            None,
        )
    }
    pub async fn DownloadRecording(&self, sessionId: &str) -> Result<RawResponse, Error> {
        self.PrepareDownloadRecording(sessionId)?
            .SendRaw(self.client)
            .await
    }
    pub async fn OpenDownloadRecording(&self, sessionId: &str) -> Result<BinaryStream, Error> {
        self.PrepareDownloadRecording(sessionId)?
            .OpenRaw(self.client)
            .await
    }
}
pub struct SkillContentResource<'a> {
    client: &'a Client,
}
impl<'a> GenSkillsResource<'a> {
    pub fn Content(&self) -> SkillContentResource<'a> {
        SkillContentResource {
            client: self.client,
        }
    }
}
impl SkillContentResource<'_> {
    pub fn PrepareRetrieve(&self, skillId: &str) -> Result<BinaryRequest, Error> {
        Binary(
            "/skills/{skill_id}/content",
            &[("skill_id", skillId)],
            &[],
            json!({}),
            "application/binary",
            None,
        )
    }
    pub async fn Retrieve(&self, skillId: &str) -> Result<RawResponse, Error> {
        self.PrepareRetrieve(skillId)?.SendRaw(self.client).await
    }
    pub async fn OpenRetrieve(&self, skillId: &str) -> Result<BinaryStream, Error> {
        self.PrepareRetrieve(skillId)?.OpenRaw(self.client).await
    }
}
pub struct SkillVersionContentResource<'a> {
    client: &'a Client,
}
impl<'a> GenSkillsVersionsResource<'a> {
    pub fn Content(&self) -> SkillVersionContentResource<'a> {
        SkillVersionContentResource {
            client: self.client,
        }
    }
}
impl SkillVersionContentResource<'_> {
    pub fn PrepareRetrieve(&self, skillId: &str, version: &str) -> Result<BinaryRequest, Error> {
        Binary(
            "/skills/{skill_id}/versions/{version}/content",
            &[("skill_id", skillId), ("version", version)],
            &[],
            json!({}),
            "application/binary",
            None,
        )
    }
    pub async fn Retrieve(&self, skillId: &str, version: &str) -> Result<RawResponse, Error> {
        self.PrepareRetrieve(skillId, version)?
            .SendRaw(self.client)
            .await
    }
    pub async fn OpenRetrieve(&self, skillId: &str, version: &str) -> Result<BinaryStream, Error> {
        self.PrepareRetrieve(skillId, version)?
            .OpenRaw(self.client)
            .await
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VideoDownloadVariant {
    Video,
    Thumbnail,
    Spritesheet,
}
impl GenVideosResource<'_> {
    pub fn PrepareDownloadContent(
        &self,
        videoId: &str,
        variant: Option<VideoDownloadVariant>,
    ) -> Result<BinaryRequest, Error> {
        DeprecatedBinary(self.client, "client.videos.download_content", || {
            Binary(
                "/videos/{video_id}/content",
                &[("video_id", videoId)],
                &["variant"],
                json!({"variant":variant}),
                "application/binary",
                None,
            )
        })
    }
    pub async fn DownloadContent(
        &self,
        videoId: &str,
        variant: Option<VideoDownloadVariant>,
    ) -> Result<RawResponse, Error> {
        self.PrepareDownloadContent(videoId, variant)?
            .SendRaw(self.client)
            .await
    }
    pub async fn OpenDownloadContent(
        &self,
        videoId: &str,
        variant: Option<VideoDownloadVariant>,
    ) -> Result<BinaryStream, Error> {
        self.PrepareDownloadContent(videoId, variant)?
            .OpenRaw(self.client)
            .await
    }
}

#[derive(Clone)]
enum UploadBody {
    Json(Value),
    Form(MultipartBody),
    Sdp(Vec<u8>),
}
pub struct UploadRequest<T> {
    path: String,
    body: UploadBody,
    accept: &'static str,
    options: RequestOptions,
    result: PhantomData<fn() -> T>,
    operationNotice: Option<crate::Deprecation::DeprecationNotice>,
}
impl<T> fmt::Debug for UploadRequest<T> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.debug_struct("UploadRequest")
            .field("accept", &self.accept)
            .finish_non_exhaustive()
    }
}
impl<T> UploadRequest<T> {
    fn New(path: String, body: UploadBody) -> Self {
        Self {
            path,
            body,
            accept: "application/json",
            options: RequestOptions::New(),
            result: PhantomData,
            operationNotice: None,
        }
    }
    pub fn OperationNotice(&self) -> Option<crate::Deprecation::DeprecationNotice> {
        self.operationNotice
    }
    fn NotifyDeprecation(&self, client: &Client) {
        if let Some(notice) = self.operationNotice {
            client.ReportDeprecationNotice(notice);
        }
    }
    fn Sdp(mut self) -> Self {
        self.accept = "application/sdp";
        self
    }
    pub fn Path(&self) -> &str {
        &self.path
    }
    pub fn WithOptions(mut self, options: RequestOptions) -> Self {
        self.options = options;
        self
    }
    pub async fn SendRaw(&self, client: &Client) -> Result<RawResponse, Error> {
        self.NotifyDeprecation(client);
        let options = self.options.clone().FixedAccept(self.accept);
        match &self.body {
            UploadBody::Json(value) => {
                client
                    .RequestRawWithOptions(Method::POST, &self.path, &[], Some(value), &options)
                    .await
            }
            UploadBody::Form(form) => {
                client
                    .RequestMultipartRawWithOptions(Method::POST, &self.path, &[], form, &options)
                    .await
            }
            UploadBody::Sdp(bytes) => client.RequestSdpRaw(&self.path, bytes, &options).await,
        }
    }
    pub async fn OpenRaw(&self, client: &Client) -> Result<BinaryStream, Error> {
        self.NotifyDeprecation(client);
        let options = self.options.clone().FixedAccept(self.accept);
        match &self.body {
            UploadBody::Json(value) => {
                client
                    .OpenRawWithOptions(Method::POST, &self.path, &[], Some(value), &options)
                    .await
            }
            UploadBody::Form(form) => {
                client
                    .OpenMultipartRawWithOptions(Method::POST, &self.path, &[], form, &options)
                    .await
            }
            UploadBody::Sdp(bytes) => client.OpenSdpRaw(&self.path, bytes, &options).await,
        }
    }
}
fn DeprecatedUpload<T>(
    client: &Client,
    operation: &str,
    build: impl FnOnce() -> Result<UploadRequest<T>, Error>,
) -> Result<UploadRequest<T>, Error> {
    let notice = crate::Deprecation::OperationDeprecation(operation).copied();
    match build() {
        Ok(mut plan) => {
            plan.operationNotice = notice;
            Ok(plan)
        }
        Err(error) => {
            if let Some(notice) = notice {
                client.ReportDeprecationNotice(notice);
            }
            Err(error)
        }
    }
}
impl<T: DeserializeOwned> UploadRequest<T> {
    pub async fn Send(&self, client: &Client) -> Result<T, Error> {
        self.NotifyDeprecation(client);
        let options = self.options.clone().FixedAccept(self.accept);
        match &self.body {
            UploadBody::Json(value) => {
                client
                    .RequestWithOptions(Method::POST, &self.path, &[], Some(value), &options)
                    .await
            }
            UploadBody::Form(form) => {
                client
                    .RequestMultipartWithOptions(Method::POST, &self.path, &[], form, &options)
                    .await
            }
            UploadBody::Sdp(bytes) => client.RequestSdpTyped(&self.path, bytes, &options).await,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct ContainerFileCreateRequest {
    pub file: Option<FileData>,
    pub fileId: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContainerFileCreateResponse {
    pub id: String,
    pub bytes: i64,
    #[serde(rename = "container_id")]
    pub containerId: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: ContainerFileObject,
    pub path: String,
    pub source: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContainerFileObject {
    #[serde(rename = "container.file")]
    File,
}
impl GenContainersFilesResource<'_> {
    pub fn PrepareCreate(
        &self,
        containerId: &str,
        request: &ContainerFileCreateRequest,
    ) -> Result<UploadRequest<ContainerFileCreateResponse>, Error> {
        let path = Path(
            "/containers/{container_id}/files",
            &[("container_id", containerId)],
        )?;
        let mut fields = json!({});
        if let Some(id) = &request.fileId {
            fields["file_id"] = json!(id);
        }
        let body = if let Some(file) = &request.file {
            UploadBody::Form(AddMediaFile(MediaForm(&fields)?, "file", file.clone())?)
        } else {
            UploadBody::Json(fields)
        };
        Ok(UploadRequest::New(path, body))
    }
    pub async fn Create(
        &self,
        containerId: &str,
        request: &ContainerFileCreateRequest,
    ) -> Result<ContainerFileCreateResponse, Error> {
        self.PrepareCreate(containerId, request)?
            .Send(self.client)
            .await
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceOutcome {
    Detected,
    NotDetected,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceValidation {
    Trusted,
    Valid,
    Invalid,
    NotPresent,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ProvenanceResult {
    #[serde(rename = "c2pa")]
    C2pa {
        #[serde(rename = "generated_at", default)]
        generatedAt: Option<String>,
        #[serde(default)]
        issuer: Option<String>,
        #[serde(default)]
        model: Option<String>,
        outcome: ProvenanceOutcome,
        #[serde(rename = "validation_state")]
        validationState: ProvenanceValidation,
    },
    #[serde(rename = "synthid")]
    SynthId {
        #[serde(rename = "generated_at", default)]
        generatedAt: Option<String>,
        #[serde(default)]
        model: Option<String>,
        outcome: ProvenanceOutcome,
    },
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum ProvenanceObject {
    #[serde(rename = "content_provenance_check")]
    Check,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContentProvenanceCheck {
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: ProvenanceObject,
    pub results: Vec<ProvenanceResult>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
pub struct ContentProvenanceChecksResource<'a> {
    client: &'a Client,
}
impl Client {
    pub fn ContentProvenanceChecks(&self) -> ContentProvenanceChecksResource<'_> {
        ContentProvenanceChecksResource { client: self }
    }
}
impl ContentProvenanceChecksResource<'_> {
    pub fn PrepareCreate(
        &self,
        file: &FileData,
    ) -> Result<UploadRequest<ContentProvenanceCheck>, Error> {
        let form = AddMediaFile(MultipartBody::New(), "file", file.clone())?;
        Ok(UploadRequest::New(
            "content_provenance_checks".into(),
            UploadBody::Form(form),
        ))
    }
    pub async fn Create(&self, file: &FileData) -> Result<ContentProvenanceCheck, Error> {
        self.PrepareCreate(file)?.Send(self.client).await
    }
}

#[derive(Clone, Debug)]
pub enum SkillFiles {
    Single(FileData),
    Many(Vec<FileData>),
}
#[derive(Clone, Debug, Default)]
pub struct SkillCreateRequest {
    pub files: Option<SkillFiles>,
}
#[derive(Clone, Debug, Default)]
pub struct SkillVersionCreateRequest {
    pub default: Option<bool>,
    pub files: Option<SkillFiles>,
}
fn SkillUpload(fields: Value, files: Option<&SkillFiles>) -> Result<UploadBody, Error> {
    let Some(files) = files else {
        return Ok(UploadBody::Json(fields));
    };
    let form = MediaForm(&fields)?;
    match files {
        SkillFiles::Single(file) => {
            Ok(UploadBody::Form(AddMediaFile(form, "files", file.clone())?))
        }
        SkillFiles::Many(files) if files.is_empty() => Ok(UploadBody::Json(fields)),
        SkillFiles::Many(files) => {
            let mut form = form;
            for file in files {
                form = AddMediaFile(form, "files[]", file.clone())?;
            }
            Ok(UploadBody::Form(form))
        }
    }
}
impl GenSkillsResource<'_> {
    pub fn PrepareCreate(
        &self,
        request: &SkillCreateRequest,
    ) -> Result<UploadRequest<GenSkill>, Error> {
        Ok(UploadRequest::New(
            "skills".into(),
            SkillUpload(json!({}), request.files.as_ref())?,
        ))
    }
    pub async fn Create(&self, request: &SkillCreateRequest) -> Result<GenSkill, Error> {
        self.PrepareCreate(request)?.Send(self.client).await
    }
}
impl GenSkillsVersionsResource<'_> {
    pub fn PrepareCreate(
        &self,
        skillId: &str,
        request: &SkillVersionCreateRequest,
    ) -> Result<UploadRequest<GenSkillsSkillVersion>, Error> {
        let path = Path("/skills/{skill_id}/versions", &[("skill_id", skillId)])?;
        let fields = if let Some(value) = request.default {
            json!({"default":value})
        } else {
            json!({})
        };
        Ok(UploadRequest::New(
            path,
            SkillUpload(fields, request.files.as_ref())?,
        ))
    }
    pub async fn Create(
        &self,
        skillId: &str,
        request: &SkillVersionCreateRequest,
    ) -> Result<GenSkillsSkillVersion, Error> {
        self.PrepareCreate(skillId, request)?
            .Send(self.client)
            .await
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoSeconds {
    #[serde(rename = "4")]
    Four,
    #[serde(rename = "8")]
    Eight,
    #[serde(rename = "12")]
    Twelve,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoExtensionSeconds {
    #[serde(rename = "4")]
    Four,
    #[serde(rename = "8")]
    Eight,
    #[serde(rename = "12")]
    Twelve,
    #[serde(rename = "16")]
    Sixteen,
    #[serde(rename = "20")]
    Twenty,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VideoSize {
    #[serde(rename = "720x1280")]
    Portrait,
    #[serde(rename = "1280x720")]
    Landscape,
    #[serde(rename = "1024x1792")]
    LargePortrait,
    #[serde(rename = "1792x1024")]
    LargeLandscape,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ImageInputReferenceParam {
    #[serde(rename = "file_id", default, skip_serializing_if = "Option::is_none")]
    pub fileId: Option<String>,
    #[serde(rename = "image_url", default, skip_serializing_if = "Option::is_none")]
    pub imageUrl: Option<String>,
}
#[derive(Clone, Debug)]
pub enum VideoInputReference {
    File(FileData),
    Image(ImageInputReferenceParam),
}
#[derive(Clone, Debug)]
pub enum VideoSource {
    File(FileData),
    Reference { id: String },
}
#[derive(Clone, Debug)]
pub struct VideoCreateRequest {
    pub prompt: String,
    pub inputReference: Option<VideoInputReference>,
    pub model: Option<String>,
    pub seconds: Option<VideoSeconds>,
    pub size: Option<VideoSize>,
}
#[derive(Clone, Debug)]
pub struct VideoEditRequest {
    pub prompt: String,
    pub video: VideoSource,
}
#[derive(Clone, Debug)]
pub struct VideoExtendRequest {
    pub prompt: String,
    pub seconds: VideoExtensionSeconds,
    pub video: VideoSource,
}
#[derive(Clone, Debug)]
pub struct VideoCreateCharacterRequest {
    pub name: String,
    pub video: FileData,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VideoCreateCharacterResponse {
    #[serde(default)]
    pub id: Option<String>,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
fn VideoSourceForm(mut fields: Value, video: &VideoSource) -> Result<MultipartBody, Error> {
    match video {
        VideoSource::File(file) => AddMediaFile(MediaForm(&fields)?, "video", file.clone()),
        VideoSource::Reference { id } => {
            fields["video"] = json!({"id":id});
            MediaForm(&fields)
        }
    }
}
impl GenVideosResource<'_> {
    pub fn PrepareCreate(
        &self,
        request: &VideoCreateRequest,
    ) -> Result<UploadRequest<GenVideo>, Error> {
        DeprecatedUpload(self.client, "client.videos.create", || {
            let mut fields = json!({"prompt":request.prompt,"model":request.model,"seconds":request.seconds,"size":request.size});
            let form = match &request.inputReference {
                Some(VideoInputReference::File(file)) => {
                    AddMediaFile(MediaForm(&fields)?, "input_reference", file.clone())?
                }
                Some(VideoInputReference::Image(reference)) => {
                    fields["input_reference"] = serde_json::to_value(reference)?;
                    MediaForm(&fields)?
                }
                None => MediaForm(&fields)?,
            };
            Ok(UploadRequest::New("videos".into(), UploadBody::Form(form)))
        })
    }
    pub async fn Create(&self, request: &VideoCreateRequest) -> Result<GenVideo, Error> {
        self.PrepareCreate(request)?.Send(self.client).await
    }
    pub fn PrepareCreateCharacter(
        &self,
        request: &VideoCreateCharacterRequest,
    ) -> Result<UploadRequest<VideoCreateCharacterResponse>, Error> {
        DeprecatedUpload(self.client, "client.videos.create_character", || {
            Ok(UploadRequest::New(
                "videos/characters".into(),
                UploadBody::Form(AddMediaFile(
                    MediaForm(&json!({"name":request.name}))?,
                    "video",
                    request.video.clone(),
                )?),
            ))
        })
    }
    pub async fn CreateCharacter(
        &self,
        request: &VideoCreateCharacterRequest,
    ) -> Result<VideoCreateCharacterResponse, Error> {
        self.PrepareCreateCharacter(request)?
            .Send(self.client)
            .await
    }
    pub fn PrepareEdit(
        &self,
        request: &VideoEditRequest,
    ) -> Result<UploadRequest<GenVideo>, Error> {
        DeprecatedUpload(self.client, "client.videos.edit", || {
            Ok(UploadRequest::New(
                "videos/edits".into(),
                UploadBody::Form(VideoSourceForm(
                    json!({"prompt":request.prompt}),
                    &request.video,
                )?),
            ))
        })
    }
    pub async fn Edit(&self, request: &VideoEditRequest) -> Result<GenVideo, Error> {
        self.PrepareEdit(request)?.Send(self.client).await
    }
    pub fn PrepareExtend(
        &self,
        request: &VideoExtendRequest,
    ) -> Result<UploadRequest<GenVideo>, Error> {
        DeprecatedUpload(self.client, "client.videos.extend", || {
            Ok(UploadRequest::New(
                "videos/extensions".into(),
                UploadBody::Form(VideoSourceForm(
                    json!({"prompt":request.prompt,"seconds":request.seconds}),
                    &request.video,
                )?),
            ))
        })
    }
    pub async fn Extend(&self, request: &VideoExtendRequest) -> Result<GenVideo, Error> {
        self.PrepareExtend(request)?.Send(self.client).await
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RealtimeCallKind {
    #[serde(rename = "realtime")]
    Realtime,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RealtimeInclude {
    #[serde(rename = "item.input_audio_transcription.logprobs")]
    InputAudioTranscriptionLogprobs,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RealtimeModality {
    Text,
    Audio,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RealtimeInfinity {
    #[serde(rename = "inf")]
    Inf,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RealtimeOutputLimit {
    Count(i64),
    Infinity(RealtimeInfinity),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct RealtimeCallSession {
    #[serde(rename = "type")]
    pub kind: RealtimeCallKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub include: Option<Vec<RealtimeInclude>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
    #[serde(
        rename = "max_output_tokens",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub maxOutputTokens: Option<RealtimeOutputLimit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(
        rename = "output_modalities",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub outputModalities: Option<Vec<RealtimeModality>>,
    #[serde(
        rename = "parallel_tool_calls",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub parallelToolCalls: Option<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub prompt: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<Value>,
    #[serde(
        rename = "tool_choice",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub toolChoice: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tracing: Optional<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncation: Option<Value>,
}
impl fmt::Debug for RealtimeCallSession {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("RealtimeCallSession { .. }")
    }
}
pub struct SdpRequest(UploadRequest<Value>);
impl SdpRequest {
    pub fn WithOptions(self, options: RequestOptions) -> Self {
        Self(self.0.WithOptions(options))
    }
    pub async fn SendRaw(&self, client: &Client) -> Result<RawResponse, Error> {
        self.0.SendRaw(client).await
    }
    pub async fn OpenRaw(&self, client: &Client) -> Result<BinaryStream, Error> {
        self.0.OpenRaw(client).await
    }
}

#[derive(Clone)]
pub struct RealtimeCallCreateRequest {
    pub sdp: String,
    pub session: Optional<RealtimeCallSession>,
}
impl GenRealtimeCallsResource<'_> {
    pub fn PrepareCreate(&self, request: &RealtimeCallCreateRequest) -> Result<SdpRequest, Error> {
        let body = match &request.session {
            Optional::Missing => UploadBody::Sdp(request.sdp.as_bytes().to_vec()),
            Optional::Null => UploadBody::Form(
                MultipartBody::New()
                    .WithTypedPart("sdp", "application/sdp", request.sdp.as_bytes())?
                    .WithTypedPart("session", "application/json", b"null")?,
            ),
            Optional::Value(session) => UploadBody::Form(
                MultipartBody::New()
                    .WithTypedPart("sdp", "application/sdp", request.sdp.as_bytes())?
                    .WithTypedPart("session", "application/json", &serde_json::to_vec(session)?)?,
            ),
        };
        Ok(SdpRequest(
            UploadRequest::New("realtime/calls".into(), body).Sdp(),
        ))
    }
    pub async fn Create(&self, request: &RealtimeCallCreateRequest) -> Result<RawResponse, Error> {
        self.PrepareCreate(request)?.SendRaw(self.client).await
    }
    pub async fn OpenCreate(
        &self,
        request: &RealtimeCallCreateRequest,
    ) -> Result<BinaryStream, Error> {
        self.PrepareCreate(request)?.OpenRaw(self.client).await
    }
}
