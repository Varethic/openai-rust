use crate::Files::FileData;
use crate::MediaFormsModule::{AddMediaFile, MediaForm};
use crate::Models::Optional;
use crate::{
    BinaryStream, Client, Error, MultipartBody, NonStreamingFlag, RawResponse, RequestOptions,
    SseStream,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageBackground {
    #[serde(rename = "transparent")]
    Transparent,
    #[serde(rename = "opaque")]
    Opaque,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageComplexity {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageModeration {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageOutputFormat {
    #[serde(rename = "png")]
    Png,
    #[serde(rename = "webp")]
    Webp,
    #[serde(rename = "jpeg")]
    Jpeg,
    #[serde(rename = "gif")]
    Gif,
    #[serde(rename = "svg")]
    Svg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageQuality {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
    #[serde(rename = "max")]
    Max,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "standard")]
    Standard,
    #[serde(rename = "hd")]
    Hd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageResponseFormat {
    #[serde(rename = "url")]
    Url,
    #[serde(rename = "b64_json")]
    B64Json,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageStyle {
    #[serde(rename = "vivid")]
    Vivid,
    #[serde(rename = "natural")]
    Natural,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SvgReasoningEffort {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "minimal")]
    Minimal,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageInputFidelity {
    #[serde(rename = "high")]
    High,
    #[serde(rename = "low")]
    Low,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageVariationSize {
    #[serde(rename = "256x256")]
    Size256X256,
    #[serde(rename = "512x512")]
    Size512X512,
    #[serde(rename = "1024x1024")]
    Size1024X1024,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SvgReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<SvgReasoningEffort>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ImageSvgOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<SvgReasoning>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ImageSettings {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub background: Optional<ImageBackground>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub complexity: Optional<ImageComplexity>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frame_count"
    )]
    pub frameCount: Optional<u64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "frame_duration_ms"
    )]
    pub frameDurationMs: Optional<u64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub n: Optional<u32>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_compression"
    )]
    pub outputCompression: Optional<u32>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "output_format"
    )]
    pub outputFormat: Optional<ImageOutputFormat>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "partial_images"
    )]
    pub partialImages: Optional<u32>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub quality: Optional<ImageQuality>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<ImageResponseFormat>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageGenerateRequest {
    pub prompt: String,
    #[serde(flatten)]
    pub settings: ImageSettings,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub moderation: Optional<ImageModeration>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub style: Optional<ImageStyle>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<ImageSvgOptions>,
}

fn MediaObject<T: Serialize>(value: &T, stream: bool) -> Result<Value, Error> {
    MediaObjectFlag(value, stream.then_some(true))
}
fn MediaObjectFlag<T: Serialize>(value: &T, stream: Option<bool>) -> Result<Value, Error> {
    let mut body = serde_json::to_value(value)?;
    if let Some(stream) = stream {
        body.as_object_mut()
            .ok_or_else(|| Error::InvalidRequest("Expected image request object".into()))?
            .insert("stream".into(), Value::Bool(stream));
    }
    Ok(body)
}

fn CheckPrompt(prompt: &str) -> Result<(), Error> {
    if prompt.trim().is_empty() {
        return Err(Error::InvalidRequest("Image prompt is required".into()));
    }
    Ok(())
}

impl ImageGenerateRequest {
    pub fn New(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            settings: ImageSettings::default(),
            moderation: Optional::Missing,
            style: Optional::Missing,
            svg: Optional::Missing,
        }
    }
    fn Body(&self, stream: bool) -> Result<Value, Error> {
        CheckPrompt(&self.prompt)?;
        if let Optional::Value(svg) = &self.svg
            && svg
                .model
                .as_deref()
                .is_none_or(|value| value.trim().is_empty())
        {
            return Err(Error::InvalidRequest(
                "SVG generation requires a model".into(),
            ));
        }
        MediaObject(self, stream)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ImageReference {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "file_id")]
    pub fileId: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "image_url")]
    pub imageUrl: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageFiles {
    Single(FileData),
    Multiple(Vec<FileData>),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ImageEditRequest {
    pub prompt: String,
    #[serde(flatten)]
    pub settings: ImageSettings,
    #[serde(skip)]
    pub image: Option<ImageFiles>,
    #[serde(skip)]
    pub markup: Option<FileData>,
    #[serde(skip)]
    pub mask: Option<FileData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<ImageReference>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "encrypted_edit_state"
    )]
    pub encryptedEditState: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moderation: Option<ImageModeration>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "previous_request_id"
    )]
    pub previousRequestId: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub store: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_fidelity"
    )]
    pub inputFidelity: Optional<ImageInputFidelity>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub svg: Optional<ImageSvgOptions>,
}

enum EditWire {
    Json(Value),
    Multipart(MultipartBody),
}

impl ImageEditRequest {
    pub fn New(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            settings: ImageSettings::default(),
            image: None,
            markup: None,
            mask: None,
            images: None,
            encryptedEditState: None,
            moderation: None,
            previousRequestId: None,
            store: None,
            inputFidelity: Optional::Missing,
            svg: Optional::Missing,
        }
    }

    fn Wire(self, stream: bool) -> Result<EditWire, Error> {
        self.WireFlag(stream.then_some(true))
    }
    fn WireFlag(self, stream: Option<bool>) -> Result<EditWire, Error> {
        CheckPrompt(&self.prompt)?;
        let payload = MediaObjectFlag(&self, stream)?;
        if self.image.is_none() && self.markup.is_none() && self.mask.is_none() {
            return Ok(EditWire::Json(payload));
        }
        let mut form = MediaForm(&payload)?;
        if let Some(images) = self.image {
            match images {
                ImageFiles::Single(image) => form = AddMediaFile(form, "image", image)?,
                ImageFiles::Multiple(images) => {
                    if images.is_empty() {
                        return Err(Error::InvalidRequest(
                            "Empty multiple-image attachment list".into(),
                        ));
                    }
                    for image in images {
                        form = AddMediaFile(form, "image[]", image)?;
                    }
                }
            }
        }
        if let Some(markup) = self.markup {
            form = AddMediaFile(form, "markup", markup)?;
        }
        if let Some(mask) = self.mask {
            form = AddMediaFile(form, "mask", mask)?;
        }
        Ok(EditWire::Multipart(form))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ImageVariationRequest {
    #[serde(skip)]
    pub image: FileData,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub n: Optional<u32>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<ImageResponseFormat>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub size: Optional<ImageVariationSize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

impl ImageVariationRequest {
    pub fn New(image: FileData) -> Self {
        Self {
            image,
            model: Optional::Missing,
            n: Optional::Missing,
            responseFormat: Optional::Missing,
            size: Optional::Missing,
            user: None,
        }
    }

    fn Multipart(self) -> Result<MultipartBody, Error> {
        let form = MediaForm(&serde_json::to_value(&self)?)?;
        AddMediaFile(form, "image", self.image)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImageData {
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "b64_json")]
    pub b64Json: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "encrypted_edit_state"
    )]
    pub encryptedEditState: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "revised_prompt"
    )]
    pub revisedPrompt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]

pub struct ImageTokenDetails {
    #[serde(rename = "image_tokens")]
    pub imageTokens: u64,
    #[serde(rename = "text_tokens")]
    pub textTokens: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]

pub struct ImageUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: u64,
    #[serde(rename = "input_tokens_details")]
    pub inputTokensDetails: ImageTokenDetails,
    #[serde(rename = "output_tokens")]
    pub outputTokens: u64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: u64,
    #[serde(default)]
    #[serde(rename = "output_tokens_details")]
    pub outputTokensDetails: Option<ImageTokenDetails>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]

pub struct SvgUsage {
    #[serde(rename = "input_tokens")]
    pub inputTokens: u64,
    pub model: String,
    #[serde(rename = "output_tokens")]
    pub outputTokens: u64,
    #[serde(rename = "reasoning_tokens")]
    pub reasoningTokens: u64,
    #[serde(rename = "total_tokens")]
    pub totalTokens: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ImagesResponse {
    pub created: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<ImageBackground>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Vec<ImageData>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "output_format"
    )]
    pub outputFormat: Option<ImageOutputFormat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<ImageQuality>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "svg_usage")]
    pub svgUsage: Option<SvgUsage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage: Option<ImageUsage>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]

pub struct PartialImage {
    #[serde(rename = "b64_json")]
    pub b64Json: String,
    pub background: ImageBackground,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "output_format")]
    pub outputFormat: ImageOutputFormat,
    #[serde(rename = "partial_image_index")]
    pub partialImageIndex: i64,
    pub quality: ImageQuality,
    pub size: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]

pub struct CompletedImage {
    #[serde(rename = "b64_json")]
    pub b64Json: String,
    pub background: ImageBackground,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "output_format")]
    pub outputFormat: ImageOutputFormat,
    pub quality: ImageQuality,
    pub size: String,
    pub usage: ImageUsage,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    #[serde(rename = "safety_identifier")]
    pub safetyIdentifier: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ImageStreamEvent {
    #[serde(rename = "image_generation.partial_image")]
    GenerationPartial(PartialImage),
    #[serde(rename = "image_generation.completed")]
    GenerationCompleted(CompletedImage),
    #[serde(rename = "image_edit.partial_image")]
    EditPartial(PartialImage),
    #[serde(rename = "image_edit.completed")]
    EditCompleted(CompletedImage),
}

pub struct ImagesResource<'a> {
    client: &'a Client,
}

impl Client {
    pub fn Images(&self) -> ImagesResource<'_> {
        ImagesResource { client: self }
    }
}

impl ImagesResource<'_> {
    pub async fn GenerateRaw(
        &self,
        request: &ImageGenerateRequest,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        let body = request.Body(false)?;
        self.client
            .RequestRawWithOptions(
                Method::POST,
                "images/generations",
                &[],
                Some(&body),
                options,
            )
            .await
    }
    pub async fn Generate(&self, request: &ImageGenerateRequest) -> Result<ImagesResponse, Error> {
        let body = request.Body(false)?;
        self.client
            .Request(Method::POST, "images/generations", &[], Some(&body))
            .await
    }
    pub async fn GenerateStream(&self, request: &ImageGenerateRequest) -> Result<SseStream, Error> {
        let body = request.Body(true)?;
        self.client
            .Open(Method::POST, "images/generations", &[], Some(&body))
            .await
    }
    pub async fn EditRaw(
        &self,
        request: ImageEditRequest,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.EditRawWithFlag(request, NonStreamingFlag::Omitted, options)
            .await
    }
    pub async fn EditRawWithFlag(
        &self,
        request: ImageEditRequest,
        flag: NonStreamingFlag,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        match request.WireFlag(flag.WireValue())? {
            EditWire::Json(body) => {
                self.client
                    .RequestRawWithOptions(Method::POST, "images/edits", &[], Some(&body), options)
                    .await
            }
            EditWire::Multipart(body) => {
                self.client
                    .RequestMultipartRawWithOptions(
                        Method::POST,
                        "images/edits",
                        &[],
                        &body,
                        options,
                    )
                    .await
            }
        }
    }
    pub async fn Edit(&self, request: ImageEditRequest) -> Result<ImagesResponse, Error> {
        self.EditWithFlag(request, NonStreamingFlag::Omitted).await
    }
    pub async fn EditWithFlag(
        &self,
        request: ImageEditRequest,
        flag: NonStreamingFlag,
    ) -> Result<ImagesResponse, Error> {
        match request.WireFlag(flag.WireValue())? {
            EditWire::Json(body) => {
                self.client
                    .Request(Method::POST, "images/edits", &[], Some(&body))
                    .await
            }
            EditWire::Multipart(body) => {
                self.client
                    .RequestMultipart(Method::POST, "images/edits", &[], &body)
                    .await
            }
        }
    }
    pub async fn OpenEdit(
        &self,
        request: ImageEditRequest,
        flag: NonStreamingFlag,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        match request.WireFlag(flag.WireValue())? {
            EditWire::Json(body) => {
                self.client
                    .OpenRawWithOptions(Method::POST, "images/edits", &[], Some(&body), options)
                    .await
            }
            EditWire::Multipart(body) => {
                self.client
                    .OpenMultipartRawWithOptions(Method::POST, "images/edits", &[], &body, options)
                    .await
            }
        }
    }
    pub async fn EditStream(&self, request: ImageEditRequest) -> Result<SseStream, Error> {
        match request.Wire(true)? {
            EditWire::Json(body) => {
                self.client
                    .Open(Method::POST, "images/edits", &[], Some(&body))
                    .await
            }
            EditWire::Multipart(body) => {
                self.client
                    .OpenMultipart(Method::POST, "images/edits", &[], &body)
                    .await
            }
        }
    }
    pub async fn CreateVariationRaw(
        &self,
        request: ImageVariationRequest,
        options: &RequestOptions,
    ) -> Result<RawResponse, Error> {
        self.client
            .ReportDeprecation("client.images.create_variation");
        let form = request.Multipart()?;
        self.client
            .RequestMultipartRawWithOptions(Method::POST, "images/variations", &[], &form, options)
            .await
    }
    pub async fn OpenVariation(
        &self,
        request: ImageVariationRequest,
        options: &RequestOptions,
    ) -> Result<BinaryStream, Error> {
        self.client
            .ReportDeprecation("client.images.create_variation");
        let form = request.Multipart()?;
        self.client
            .OpenMultipartRawWithOptions(Method::POST, "images/variations", &[], &form, options)
            .await
    }
    pub async fn CreateVariation(
        &self,
        request: ImageVariationRequest,
    ) -> Result<ImagesResponse, Error> {
        self.client
            .ReportDeprecation("client.images.create_variation");
        let form = request.Multipart()?;
        self.client
            .RequestMultipart(Method::POST, "images/variations", &[], &form)
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ImageWireMissingNullAndSvg() -> Result<(), Error> {
        let mut request = ImageGenerateRequest::New("fixture");
        request.settings.model = Optional::Value("model".into());
        request.settings.background = Optional::Null;
        request.settings.outputFormat = Optional::Value(ImageOutputFormat::Svg);
        request.svg = Optional::Value(ImageSvgOptions {
            model: Some("svg-fixture".into()),
            reasoning: Optional::Value(SvgReasoning {
                effort: Optional::Value(SvgReasoningEffort::High),
            }),
        });
        assert_eq!(
            request.Body(false)?,
            json!({"prompt":"fixture","model":"model","background":null,"output_format":"svg","svg":{"model":"svg-fixture","reasoning":{"effort":"high"}}})
        );
        assert_eq!(request.Body(true)?["stream"], true);
        Ok(())
    }

    #[test]
    fn ImageEditReferenceDoesNotBecomeFile() -> Result<(), Error> {
        let mut request = ImageEditRequest::New("fixture edit");
        request.images = Some(vec![ImageReference {
            fileId: Some("file-fixture".into()),
            imageUrl: None,
        }]);
        request.store = Some(false);
        let EditWire::Json(body) = request.Wire(false)? else {
            panic!("expected reference JSON");
        };
        assert_eq!(
            body,
            json!({"prompt":"fixture edit","images":[{"file_id":"file-fixture"}],"store":false})
        );
        Ok(())
    }

    #[test]
    fn StreamDiscriminatorsAndTypedUsage() -> Result<(), Error> {
        let event: ImageStreamEvent = serde_json::from_value(
            json!({"type":"image_generation.completed","b64_json":"AQI=",
            "background":"opaque","created_at":1,"output_format":"png","quality":"high","size":"1024x1024",
            "usage":{"input_tokens":2,"input_tokens_details":{"image_tokens":1,"text_tokens":1},"output_tokens":1,"total_tokens":3}}),
        )?;
        assert!(
            matches!(event,ImageStreamEvent::GenerationCompleted(value) if value.usage.totalTokens==3)
        );
        Ok(())
    }
}
